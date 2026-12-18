use std::cmp::Ordering;

use drape_core::scene::MaterialId;
use glam::Vec3;

use super::GpuScene;
use crate::pipeline::PipelineKey;
use crate::resources::PrimitiveRange;

/// One draw call with the state it needs.
#[derive(Debug, Clone, Copy)]
pub struct DrawCommand {
    pub pipeline: PipelineKey,
    pub material: MaterialId,
    pub object_offset: u32,
    pub range: PrimitiveRange,
    distance_squared: f32,
}

/// Draw calls for one frame, in submission order.
///
/// The backing vector is reused frame to frame, so steady-state rendering
/// performs no heap allocation.
#[derive(Debug, Default)]
pub struct DrawList {
    commands: Vec<DrawCommand>,
}

impl DrawList {
    pub fn rebuild(&mut self, scene: &GpuScene, eye: Vec3) {
        self.commands.clear();
        for instance in &scene.instances {
            for primitive in &scene.meshes[instance.mesh] {
                let material = primitive.material.resolve(scene.colorway);
                let world_center = instance.world_transform.transform_point3(primitive.local_center);
                self.commands.push(DrawCommand {
                    pipeline: scene.materials[material.index()].pipeline,
                    material,
                    object_offset: instance.object_offset,
                    range: primitive.range,
                    distance_squared: world_center.distance_squared(eye),
                });
            }
        }
        self.commands.sort_unstable_by(submission_order);
    }

    pub fn commands(&self) -> &[DrawCommand] {
        &self.commands
    }
}

/// Opaque draws first, grouped by pipeline then material to minimise state
/// changes; blended draws last, far to near, for correct compositing.
fn submission_order(a: &DrawCommand, b: &DrawCommand) -> Ordering {
    match (a.pipeline.blended, b.pipeline.blended) {
        (false, true) => Ordering::Less,
        (true, false) => Ordering::Greater,
        (false, false) => (a.pipeline, a.material).cmp(&(b.pipeline, b.material)),
        (true, true) => b.distance_squared.total_cmp(&a.distance_squared),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(blended: bool, material: u32, distance_squared: f32) -> DrawCommand {
        DrawCommand {
            pipeline: PipelineKey {
                blended,
                double_sided: true,
            },
            material: MaterialId(material),
            object_offset: 0,
            range: PrimitiveRange {
                first_index: 0,
                index_count: 0,
                base_vertex: 0,
            },
            distance_squared,
        }
    }

    fn sorted(mut commands: Vec<DrawCommand>) -> Vec<DrawCommand> {
        commands.sort_unstable_by(submission_order);
        commands
    }

    #[test]
    fn opaque_draws_precede_blended_draws() {
        let order = sorted(vec![command(true, 0, 1.0), command(false, 0, 1.0)]);
        assert!(!order[0].pipeline.blended);
        assert!(order[1].pipeline.blended);
    }

    #[test]
    fn opaque_draws_are_grouped_by_material() {
        let order = sorted(vec![
            command(false, 2, 0.0),
            command(false, 1, 0.0),
            command(false, 2, 0.0),
        ]);
        let materials: Vec<u32> = order.iter().map(|c| c.material.0).collect();
        assert_eq!(materials, [1, 2, 2]);
    }

    #[test]
    fn blended_draws_go_back_to_front() {
        let order = sorted(vec![
            command(true, 0, 1.0),
            command(true, 0, 9.0),
            command(true, 0, 4.0),
        ]);
        let distances: Vec<f32> = order.iter().map(|c| c.distance_squared).collect();
        assert_eq!(distances, [9.0, 4.0, 1.0]);
    }
}

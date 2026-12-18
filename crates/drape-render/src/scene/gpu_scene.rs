use drape_core::geometry::Mesh;
use drape_core::scene::{ColorwayId, Instance, MaterialBinding, Scene};
use glam::{Mat4, Vec3};

use crate::gpu::GpuContext;
use crate::resources::{GpuMaterial, ObjectBuffer, PrimitiveRange, SceneGeometry, SharedResources};

/// A primitive as the draw list sees it.
#[derive(Debug, Clone)]
pub struct GpuPrimitive {
    pub range: PrimitiveRange,
    pub material: MaterialBinding,
    pub local_center: Vec3,
}

/// A mesh placement with its slot in the object buffer.
#[derive(Debug, Clone, Copy)]
pub struct GpuInstance {
    pub mesh: usize,
    pub object_offset: u32,
    pub world_transform: Mat4,
}

/// Everything about a [`Scene`] that lives on the GPU.
#[derive(Debug)]
pub struct GpuScene {
    pub geometry: SceneGeometry,
    pub materials: Vec<GpuMaterial>,
    pub objects: ObjectBuffer,
    /// `meshes[mesh][primitive]`
    pub meshes: Vec<Vec<GpuPrimitive>>,
    pub instances: Vec<GpuInstance>,
    pub colorway: Option<ColorwayId>,
}

impl GpuScene {
    pub fn upload(gpu: &GpuContext, shared: &SharedResources, scene: &Scene) -> Self {
        let device = &gpu.device;
        let texture_views = shared.texture_uploader.upload_all(device, &gpu.queue, &scene.textures);
        let geometry = SceneGeometry::new(device, &scene.meshes);
        let transforms: Vec<Mat4> = scene
            .instances
            .iter()
            .map(|instance| instance.world_transform)
            .collect();
        let objects = ObjectBuffer::new(device, &shared.layouts.object, &transforms);

        Self {
            materials: scene
                .materials
                .iter()
                .map(|material| GpuMaterial::new(device, shared, &texture_views, material))
                .collect(),
            meshes: describe_primitives(&scene.meshes, &geometry.ranges),
            instances: describe_instances(&scene.instances, &objects),
            geometry,
            objects,
            colorway: None,
        }
    }
}

fn describe_primitives(meshes: &[Mesh], ranges: &[Vec<PrimitiveRange>]) -> Vec<Vec<GpuPrimitive>> {
    meshes
        .iter()
        .zip(ranges)
        .map(|(mesh, mesh_ranges)| {
            mesh.primitives
                .iter()
                .zip(mesh_ranges)
                .map(|(primitive, range)| GpuPrimitive {
                    range: *range,
                    material: primitive.material.clone(),
                    local_center: primitive.bounds.center(),
                })
                .collect()
        })
        .collect()
}

fn describe_instances(instances: &[Instance], objects: &ObjectBuffer) -> Vec<GpuInstance> {
    instances
        .iter()
        .enumerate()
        .map(|(index, instance)| GpuInstance {
            mesh: instance.mesh.index(),
            object_offset: objects.offset_of(index),
            world_transform: instance.world_transform,
        })
        .collect()
}

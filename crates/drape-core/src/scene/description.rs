use crate::geometry::{Aabb, Mesh};
use crate::material::{Material, Texture};

use super::{ColorwayId, Instance};

/// Everything needed to render a garment, independent of any GPU API.
#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    pub textures: Vec<Texture>,
    pub instances: Vec<Instance>,
    pub colorways: Vec<String>,
}

impl Scene {
    /// World-space bounds of every instanced primitive.
    pub fn bounds(&self) -> Aabb {
        self.instances
            .iter()
            .flat_map(|instance| {
                self.meshes[instance.mesh.index()]
                    .primitives
                    .iter()
                    .map(|primitive| primitive.bounds.transformed(&instance.world_transform))
            })
            .fold(Aabb::EMPTY, Aabb::union)
    }

    pub fn colorway_name(&self, id: ColorwayId) -> Option<&str> {
        self.colorways.get(id.0 as usize).map(String::as_str)
    }

    pub fn has_colorway(&self, id: ColorwayId) -> bool {
        (id.0 as usize) < self.colorways.len()
    }

    /// The colorway after `current`, wrapping back to "no colorway" (the defaults).
    pub fn next_colorway(&self, current: Option<ColorwayId>) -> Option<ColorwayId> {
        let next_index = current.map_or(0, |id| id.0 + 1);
        (next_index < self.colorways.len() as u32).then_some(ColorwayId(next_index))
    }
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};

    use super::*;
    use crate::geometry::Primitive;
    use crate::scene::{MaterialBinding, MaterialId, MeshId};

    fn scene_with_colorways(count: usize) -> Scene {
        Scene {
            colorways: (0..count).map(|i| format!("cw{i}")).collect(),
            ..Scene::default()
        }
    }

    #[test]
    fn next_colorway_cycles_through_all_then_back_to_default() {
        let scene = scene_with_colorways(2);
        assert_eq!(scene.next_colorway(None), Some(ColorwayId(0)));
        assert_eq!(scene.next_colorway(Some(ColorwayId(0))), Some(ColorwayId(1)));
        assert_eq!(scene.next_colorway(Some(ColorwayId(1))), None);
    }

    #[test]
    fn scene_without_colorways_stays_on_default() {
        assert_eq!(scene_with_colorways(0).next_colorway(None), None);
    }

    #[test]
    fn empty_scene_has_empty_bounds() {
        assert!(Scene::default().bounds().is_empty());
    }

    fn unit_triangle_mesh() -> Mesh {
        Mesh {
            name: None,
            primitives: vec![Primitive {
                vertices: Vec::new(),
                indices: Vec::new(),
                material: MaterialBinding::single(MaterialId(0)),
                bounds: Aabb::from_points([Vec3::ZERO, Vec3::ONE]),
            }],
        }
    }

    #[test]
    fn bounds_include_every_instance_in_world_space() {
        let scene = Scene {
            meshes: vec![unit_triangle_mesh()],
            instances: vec![
                Instance {
                    mesh: MeshId(0),
                    world_transform: Mat4::IDENTITY,
                },
                Instance {
                    mesh: MeshId(0),
                    world_transform: Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0)),
                },
            ],
            ..Scene::default()
        };
        assert_eq!(scene.bounds().min, Vec3::ZERO);
        assert_eq!(scene.bounds().max, Vec3::new(6.0, 1.0, 1.0));
    }

    #[test]
    fn meshes_without_instances_do_not_contribute_to_bounds() {
        let scene = Scene {
            meshes: vec![unit_triangle_mesh()],
            ..Scene::default()
        };
        assert!(scene.bounds().is_empty());
    }

    #[test]
    fn only_listed_colorways_exist() {
        let scene = scene_with_colorways(2);
        assert!(scene.has_colorway(ColorwayId(1)));
        assert!(!scene.has_colorway(ColorwayId(2)));
    }

    #[test]
    fn colorway_names_are_looked_up_by_id() {
        let scene = scene_with_colorways(2);
        assert_eq!(scene.colorway_name(ColorwayId(1)), Some("cw1"));
        assert_eq!(scene.colorway_name(ColorwayId(2)), None);
    }
}

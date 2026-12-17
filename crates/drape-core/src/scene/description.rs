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

    /// The colorway after `current`, wrapping back to "no colorway" (the defaults).
    pub fn next_colorway(&self, current: Option<ColorwayId>) -> Option<ColorwayId> {
        let next_index = current.map_or(0, |id| id.0 + 1);
        (next_index < self.colorways.len() as u32).then_some(ColorwayId(next_index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}

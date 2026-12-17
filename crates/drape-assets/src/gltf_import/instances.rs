use drape_core::scene::{Instance, MeshId};
use glam::Mat4;

use crate::AssetError;

/// Flattens the node hierarchy of the default scene into world-space instances.
pub fn flatten(document: &gltf::Document) -> Result<Vec<Instance>, AssetError> {
    let scene = document
        .default_scene()
        .or_else(|| document.scenes().next())
        .ok_or(AssetError::NoScene)?;

    let mut instances = Vec::new();
    for root in scene.nodes() {
        collect(&root, Mat4::IDENTITY, &mut instances);
    }
    Ok(instances)
}

fn collect(node: &gltf::Node, parent_transform: Mat4, instances: &mut Vec<Instance>) {
    let world_transform = parent_transform * Mat4::from_cols_array_2d(&node.transform().matrix());

    if let Some(mesh) = node.mesh() {
        instances.push(Instance {
            mesh: MeshId(mesh.index() as u32),
            world_transform,
        });
    }
    for child in node.children() {
        collect(&child, world_transform, instances);
    }
}

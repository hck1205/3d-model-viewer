//! glTF 2.0 importer.
//!
//! Each submodule converts one glTF concept into its Drape counterpart;
//! this module only orchestrates them.

mod colorways;
mod instances;
mod materials;
mod meshes;
mod sheen;
mod texture_transform;
mod textures;

use std::path::Path;

use drape_core::scene::Scene;

use crate::AssetError;
use textures::TextureRegistry;

/// Loads a `.gltf` (with external resources) or `.glb` file from disk.
pub fn load_gltf(path: impl AsRef<Path>) -> Result<Scene, AssetError> {
    let (document, buffers, images) = gltf::import(path)?;
    build_scene(&document, &buffers, &images)
}

/// Loads a self-contained `.glb` (or data-URI `.gltf`) from memory.
///
/// This is the entry point for web builds, where assets arrive via `fetch`.
pub fn load_gltf_from_bytes(bytes: &[u8]) -> Result<Scene, AssetError> {
    let (document, buffers, images) = gltf::import_slice(bytes)?;
    build_scene(&document, &buffers, &images)
}

fn build_scene(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
    images: &[gltf::image::Data],
) -> Result<Scene, AssetError> {
    let mut textures = TextureRegistry::new(images);
    let materials = materials::convert(document, &mut textures)?;
    let default_material = materials::default_material_id(document);
    let meshes = meshes::convert(document, buffers, default_material)?;
    let instances = instances::flatten(document)?;

    let scene = Scene {
        meshes,
        materials,
        textures: textures.into_textures(),
        instances,
        colorways: colorways::names(document),
    };
    log_summary(&scene);
    Ok(scene)
}

fn log_summary(scene: &Scene) {
    let triangles: usize = scene
        .meshes
        .iter()
        .flat_map(|mesh| &mesh.primitives)
        .map(|primitive| primitive.indices.len() / 3)
        .sum();
    log::info!(
        "imported {} meshes, {} instances, {} materials, {} textures, {} colorways, {} triangles",
        scene.meshes.len(),
        scene.instances.len(),
        scene.materials.len(),
        scene.textures.len(),
        scene.colorways.len(),
        triangles,
    );
}

//! Scene structure: node hierarchy, scene selection and colorways.

mod support;

use drape_assets::AssetError;
use drape_core::scene::{ColorwayId, MaterialId, MeshId};
use glam::{Mat4, Vec3};
use serde_json::json;
use support::GltfFixture;

/// A fixture with one triangle mesh and no nodes or scenes yet.
fn fixture_with_mesh() -> (GltfFixture, usize) {
    let mut fixture = GltfFixture::new();
    let primitive = fixture.triangle_primitive();
    let mesh = fixture.mesh(vec![primitive]);
    (fixture, mesh)
}

#[test]
fn child_transforms_are_composed_with_their_parents() {
    let (mut fixture, mesh) = fixture_with_mesh();
    let child = fixture.node(json!({ "mesh": mesh, "translation": [0.0, 1.0, 0.0] }));
    let parent =
        fixture.node(json!({ "children": [child], "translation": [10.0, 0.0, 0.0], "scale": [2.0, 2.0, 2.0] }));
    fixture.scene(&[parent]);

    let instance = fixture.load().unwrap().instances[0];
    let world_origin = instance.world_transform.transform_point3(Vec3::ZERO);
    assert!(world_origin.abs_diff_eq(Vec3::new(10.0, 2.0, 0.0), 1e-6));
}

#[test]
fn nodes_without_meshes_produce_no_instances() {
    let (mut fixture, mesh) = fixture_with_mesh();
    let child = fixture.node(json!({ "mesh": mesh }));
    let group = fixture.node(json!({ "children": [child] }));
    fixture.scene(&[group]);

    let scene = fixture.load().unwrap();
    assert_eq!(scene.instances.len(), 1);
    assert_eq!(scene.instances[0].mesh, MeshId(0));
}

#[test]
fn a_mesh_placed_twice_becomes_two_instances() {
    let (mut fixture, mesh) = fixture_with_mesh();
    let left = fixture.node(json!({ "mesh": mesh, "translation": [-1.0, 0.0, 0.0] }));
    let right = fixture.node(json!({ "mesh": mesh, "translation": [1.0, 0.0, 0.0] }));
    fixture.scene(&[left, right]);

    let scene = fixture.load().unwrap();
    assert_eq!(scene.meshes.len(), 1);
    assert_eq!(scene.instances.len(), 2);
    assert_eq!(scene.bounds().min.x, -1.0);
    assert_eq!(scene.bounds().max.x, 2.0);
}

#[test]
fn the_default_scene_is_used_when_declared() {
    let (mut fixture, mesh) = fixture_with_mesh();
    let unused = fixture.node(json!({ "mesh": mesh, "translation": [5.0, 0.0, 0.0] }));
    let used = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[unused]);
    let default_scene = fixture.scene(&[used]);
    fixture.set_default_scene(default_scene);

    let scene = fixture.load().unwrap();
    assert_eq!(scene.instances.len(), 1);
    assert_eq!(scene.instances[0].world_transform, Mat4::IDENTITY);
}

#[test]
fn the_first_scene_is_used_when_none_is_declared() {
    let (mut fixture, mesh) = fixture_with_mesh();
    let first = fixture.node(json!({ "mesh": mesh, "translation": [3.0, 0.0, 0.0] }));
    let second = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[first]);
    fixture.scene(&[second]);

    let origin = fixture.load().unwrap().instances[0]
        .world_transform
        .transform_point3(Vec3::ZERO);
    assert_eq!(origin, Vec3::new(3.0, 0.0, 0.0));
}

#[test]
fn a_document_without_scenes_is_an_error() {
    let (fixture, _) = fixture_with_mesh();
    assert!(matches!(fixture.load(), Err(AssetError::NoScene)));
}

#[test]
fn material_variants_become_colorways() {
    let mut fixture = GltfFixture::new();
    let navy = fixture.material(json!({ "name": "navy" }));
    let olive = fixture.material(json!({ "name": "olive" }));
    let mut primitive = fixture.triangle_primitive();
    primitive["material"] = json!(navy);
    primitive["extensions"] = json!({ "KHR_materials_variants": { "mappings": [
        { "material": olive, "variants": [1] },
        { "material": navy, "variants": [0] },
    ] } });
    let mesh = fixture.mesh(vec![primitive]);
    let node = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[node]);
    fixture.set_root_extension(
        "KHR_materials_variants",
        json!({ "variants": [{ "name": "Navy" }, { "name": "Olive" }] }),
    );

    let scene = fixture.load().unwrap();
    assert_eq!(scene.colorways, ["Navy", "Olive"]);

    let binding = &scene.meshes[0].primitives[0].material;
    assert_eq!(binding.resolve(None), MaterialId(navy as u32));
    assert_eq!(binding.resolve(Some(ColorwayId(1))), MaterialId(olive as u32));
    assert_eq!(scene.colorway_name(ColorwayId(1)), Some("Olive"));
}

#[test]
fn a_document_without_variants_has_no_colorways() {
    let scene = GltfFixture::single_triangle(json!({})).load().unwrap();
    assert!(scene.colorways.is_empty());
    assert!(scene.meshes[0].primitives[0].material.overrides.is_empty());
}

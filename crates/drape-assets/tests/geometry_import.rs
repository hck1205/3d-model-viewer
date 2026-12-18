//! Geometry conversion: attributes, indices, normals and bounds.

mod support;

use drape_assets::AssetError;
use glam::Vec3;
use serde_json::json;
use support::GltfFixture;

#[test]
fn positions_and_indices_are_imported() {
    let scene = GltfFixture::single_triangle(json!({})).load().unwrap();
    let primitive = &scene.meshes[0].primitives[0];

    let positions: Vec<[f32; 3]> = primitive.vertices.iter().map(|v| v.position).collect();
    assert_eq!(positions, [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
    assert_eq!(primitive.indices, [0, 1, 2]);
}

#[test]
fn missing_normals_are_computed_from_the_winding() {
    let scene = GltfFixture::single_triangle(json!({})).load().unwrap();
    for vertex in &scene.meshes[0].primitives[0].vertices {
        assert!(Vec3::from(vertex.normal).abs_diff_eq(Vec3::Z, 1e-6));
    }
}

#[test]
fn provided_normals_are_kept() {
    let mut fixture = GltfFixture::new();
    let mut primitive = fixture.triangle_primitive();
    primitive["attributes"]["NORMAL"] = json!(fixture.normals(&[[0.0, 0.0, -1.0]; 3]));
    let mesh = fixture.mesh(vec![primitive]);
    let node = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[node]);

    let scene = fixture.load().unwrap();
    assert!(
        scene.meshes[0].primitives[0]
            .vertices
            .iter()
            .all(|v| v.normal == [0.0, 0.0, -1.0])
    );
}

#[test]
fn texture_coordinates_are_imported() {
    let mut fixture = GltfFixture::new();
    let mut primitive = fixture.triangle_primitive();
    primitive["attributes"]["TEXCOORD_0"] = json!(fixture.tex_coords(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]));
    let mesh = fixture.mesh(vec![primitive]);
    let node = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[node]);

    let uvs: Vec<[f32; 2]> = fixture.load().unwrap().meshes[0].primitives[0]
        .vertices
        .iter()
        .map(|v| v.uv)
        .collect();
    assert_eq!(uvs, [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
}

#[test]
fn missing_texture_coordinates_default_to_zero() {
    let scene = GltfFixture::single_triangle(json!({})).load().unwrap();
    assert!(
        scene.meshes[0].primitives[0]
            .vertices
            .iter()
            .all(|v| v.uv == [0.0, 0.0])
    );
}

#[test]
fn non_indexed_primitives_get_sequential_indices() {
    let mut fixture = GltfFixture::new();
    let position = fixture.positions(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
    let mesh = fixture.mesh(vec![json!({ "attributes": { "POSITION": position } })]);
    let node = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[node]);

    assert_eq!(fixture.load().unwrap().meshes[0].primitives[0].indices, [0, 1, 2]);
}

#[test]
fn primitive_bounds_enclose_their_vertices() {
    let scene = GltfFixture::single_triangle(json!({})).load().unwrap();
    let bounds = scene.meshes[0].primitives[0].bounds;
    assert_eq!(bounds.min, Vec3::ZERO);
    assert_eq!(bounds.max, Vec3::new(1.0, 1.0, 0.0));
}

#[test]
fn non_triangle_primitives_are_skipped() {
    const LINES: u32 = 1;
    let mut fixture = GltfFixture::new();
    let triangle = fixture.triangle_primitive();
    let mut lines = fixture.triangle_primitive();
    lines["mode"] = json!(LINES);
    let mesh = fixture.mesh(vec![lines, triangle]);
    let node = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[node]);

    assert_eq!(fixture.load().unwrap().meshes[0].primitives.len(), 1);
}

#[test]
fn primitive_without_positions_is_rejected_by_validation() {
    let mut fixture = GltfFixture::new();
    let normal = fixture.normals(&[[0.0, 0.0, 1.0]; 3]);
    let mesh = fixture.mesh(vec![json!({ "attributes": { "NORMAL": normal } })]);
    let node = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[node]);

    let result = fixture.load();
    assert!(
        matches!(result, Err(AssetError::Gltf(gltf::Error::Validation(_)))),
        "{result:?}"
    );
}

#[test]
fn malformed_input_is_reported_as_a_gltf_error() {
    assert!(matches!(
        drape_assets::load_gltf_from_bytes(b"not gltf"),
        Err(AssetError::Gltf(_))
    ));
}

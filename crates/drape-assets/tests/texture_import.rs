//! Texture conversion: colour spaces, sharing and UV transforms.

mod support;

use drape_core::material::{ColorSpace, MaterialTextures, UvTransform};
use drape_core::scene::Scene;
use glam::Vec2;
use serde_json::{Value, json};
use support::GltfFixture;

/// Imports a triangle whose material is built by `material` from a fixture.
fn import_with_material(build_material: impl FnOnce(&mut GltfFixture) -> Value) -> Scene {
    let mut fixture = GltfFixture::new();
    let material = build_material(&mut fixture);
    let material = fixture.material(material);
    let mut primitive = fixture.triangle_primitive();
    primitive["material"] = json!(material);
    let mesh = fixture.mesh(vec![primitive]);
    let node = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[node]);
    fixture.use_extension("KHR_texture_transform");
    fixture.load().unwrap()
}

fn textures_of_first_material(scene: &Scene) -> MaterialTextures {
    scene.materials[0].textures
}

#[test]
fn colour_maps_are_srgb_and_data_maps_are_linear() {
    let scene = import_with_material(|fixture| {
        let base = fixture.texture();
        let normal = fixture.texture();
        json!({ "pbrMetallicRoughness": { "baseColorTexture": { "index": base } }, "normalTexture": { "index": normal } })
    });
    let maps = textures_of_first_material(&scene);

    let color_space =
        |slot: Option<drape_core::material::TextureSlot>| scene.textures[slot.unwrap().texture.0 as usize].color_space;
    assert_eq!(color_space(maps.base_color), ColorSpace::Srgb);
    assert_eq!(color_space(maps.normal), ColorSpace::Linear);
}

#[test]
fn an_image_reused_in_the_same_colour_space_is_uploaded_once() {
    let scene = import_with_material(|fixture| {
        let texture = fixture.texture();
        json!({ "pbrMetallicRoughness": { "baseColorTexture": { "index": texture } }, "emissiveTexture": { "index": texture } })
    });
    let maps = textures_of_first_material(&scene);

    assert_eq!(scene.textures.len(), 1);
    assert_eq!(maps.base_color.unwrap().texture, maps.emissive.unwrap().texture);
}

#[test]
fn an_image_used_as_colour_and_data_becomes_two_textures() {
    let scene = import_with_material(|fixture| {
        let texture = fixture.texture();
        json!({ "pbrMetallicRoughness": { "baseColorTexture": { "index": texture } }, "occlusionTexture": { "index": texture } })
    });
    assert_eq!(scene.textures.len(), 2);
}

#[test]
fn decoded_pixels_are_expanded_to_rgba8() {
    let scene = import_with_material(|fixture| {
        let texture = fixture.texture();
        json!({ "pbrMetallicRoughness": { "baseColorTexture": { "index": texture } } })
    });
    let texture = &scene.textures[0];
    assert_eq!((texture.width, texture.height), (1, 1));
    assert_eq!(texture.rgba8.len(), 4);
}

#[test]
fn texture_without_transform_uses_identity() {
    let scene = import_with_material(|fixture| {
        let texture = fixture.texture();
        json!({ "pbrMetallicRoughness": { "baseColorTexture": { "index": texture } } })
    });
    assert_eq!(
        textures_of_first_material(&scene).base_color.unwrap().uv_transform,
        UvTransform::IDENTITY
    );
}

#[test]
fn transform_on_a_regular_texture_reference_is_imported() {
    let scene = import_with_material(|fixture| {
        let texture = fixture.texture();
        json!({ "pbrMetallicRoughness": { "baseColorTexture": {
            "index": texture,
            "extensions": { "KHR_texture_transform": { "scale": [4.0, 2.0], "offset": [0.5, 0.0] } },
        } } })
    });
    let transform = textures_of_first_material(&scene).base_color.unwrap().uv_transform;
    assert_eq!(transform.apply(Vec2::ONE), Vec2::new(4.5, 2.0));
}

#[test]
fn transform_on_a_normal_texture_reference_is_imported() {
    let scene = import_with_material(|fixture| {
        let texture = fixture.texture();
        json!({ "normalTexture": {
            "index": texture,
            "extensions": { "KHR_texture_transform": { "scale": [8.0, 8.0] } },
        } })
    });
    let transform = textures_of_first_material(&scene).normal.unwrap().uv_transform;
    assert_eq!(transform.apply(Vec2::ONE), Vec2::splat(8.0));
}

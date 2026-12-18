//! Material conversion: PBR factors, alpha, sidedness and fabric layers.

mod support;

use drape_core::material::{AlphaMode, Material, Sheen};
use drape_core::scene::MaterialId;
use glam::{Vec3, Vec4};
use serde_json::{Value, json};
use support::GltfFixture;

/// Imports a single triangle using `material` and returns that material.
fn import_material(material: Value) -> Material {
    let mut fixture = GltfFixture::new();
    let id = fixture.material(material);
    let mut primitive = fixture.triangle_primitive();
    primitive["material"] = json!(id);
    let mesh = fixture.mesh(vec![primitive]);
    let node = fixture.node(json!({ "mesh": mesh }));
    fixture.scene(&[node]);
    fixture.use_extension("KHR_materials_sheen");
    fixture.use_extension("KHR_materials_emissive_strength");

    fixture.load().unwrap().materials.swap_remove(id)
}

#[test]
fn pbr_factors_are_imported() {
    let material = import_material(json!({
        "name": "denim",
        "pbrMetallicRoughness": { "baseColorFactor": [0.1, 0.2, 0.3, 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.8 },
    }));
    assert_eq!(material.name.as_deref(), Some("denim"));
    assert_eq!(material.base_color, Vec4::new(0.1, 0.2, 0.3, 1.0));
    assert_eq!(material.metallic, 0.0);
    assert_eq!(material.roughness, 0.8);
}

#[test]
fn unspecified_factors_use_gltf_defaults() {
    let material = import_material(json!({}));
    let defaults = Material::default();
    assert_eq!(material.base_color, defaults.base_color);
    assert_eq!(material.metallic, defaults.metallic);
    assert_eq!(material.roughness, defaults.roughness);
    assert_eq!(material.alpha_mode, AlphaMode::Opaque);
    assert!(!material.double_sided);
}

#[test]
fn mask_mode_keeps_its_cutoff() {
    let material = import_material(json!({ "alphaMode": "MASK", "alphaCutoff": 0.3 }));
    assert_eq!(material.alpha_mode, AlphaMode::Mask { cutoff: 0.3 });
}

#[test]
fn mask_mode_without_cutoff_uses_one_half() {
    let material = import_material(json!({ "alphaMode": "MASK" }));
    assert_eq!(material.alpha_mode, AlphaMode::Mask { cutoff: 0.5 });
}

#[test]
fn blend_mode_is_imported() {
    assert_eq!(
        import_material(json!({ "alphaMode": "BLEND" })).alpha_mode,
        AlphaMode::Blend
    );
}

#[test]
fn double_sided_flag_is_imported() {
    assert!(import_material(json!({ "doubleSided": true })).double_sided);
}

#[test]
fn emissive_strength_scales_the_emissive_factor() {
    let material = import_material(json!({
        "emissiveFactor": [1.0, 0.5, 0.0],
        "extensions": { "KHR_materials_emissive_strength": { "emissiveStrength": 4.0 } },
    }));
    assert_eq!(material.emissive, Vec3::new(4.0, 2.0, 0.0));
}

#[test]
fn sheen_extension_is_imported() {
    let material = import_material(json!({
        "extensions": { "KHR_materials_sheen": { "sheenColorFactor": [0.9, 0.8, 0.7], "sheenRoughnessFactor": 0.4 } },
    }));
    assert_eq!(
        material.sheen,
        Sheen {
            color: Vec3::new(0.9, 0.8, 0.7),
            roughness: 0.4
        }
    );
}

#[test]
fn material_without_sheen_has_no_sheen() {
    assert_eq!(import_material(json!({})).sheen, Sheen::NONE);
}

#[test]
fn primitive_without_material_uses_the_appended_default() {
    let scene = GltfFixture::single_triangle(json!({})).load().unwrap();
    let default_id = MaterialId(scene.materials.len() as u32 - 1);

    assert_eq!(scene.meshes[0].primitives[0].material.default, default_id);
    assert_eq!(scene.materials[default_id.index()], Material::default());
}

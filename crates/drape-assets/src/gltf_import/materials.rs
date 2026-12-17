use drape_core::material::{AlphaMode, ColorSpace, Material, MaterialTextures, TextureSlot, UvTransform};
use drape_core::scene::MaterialId;
use glam::{Vec3, Vec4};

use super::{sheen, texture_transform};
use super::textures::TextureRegistry;
use crate::AssetError;

/// Converts every glTF material, then appends the glTF default material
/// (used by primitives that reference none) at [`default_material_id`].
pub fn convert(document: &gltf::Document, textures: &mut TextureRegistry) -> Result<Vec<Material>, AssetError> {
    let mut materials = document
        .materials()
        .map(|material| convert_one(&material, textures))
        .collect::<Result<Vec<_>, _>>()?;
    materials.push(Material::default());
    Ok(materials)
}

pub fn default_material_id(document: &gltf::Document) -> MaterialId {
    MaterialId(document.materials().len() as u32)
}

fn convert_one(material: &gltf::Material, textures: &mut TextureRegistry) -> Result<Material, AssetError> {
    let pbr = material.pbr_metallic_roughness();
    let emissive_strength = material.emissive_strength().unwrap_or(1.0);

    Ok(Material {
        name: material.name().map(str::to_owned),
        base_color: Vec4::from(pbr.base_color_factor()),
        metallic: pbr.metallic_factor(),
        roughness: pbr.roughness_factor(),
        normal_scale: material.normal_texture().map_or(1.0, |normal| normal.scale()),
        occlusion_strength: material.occlusion_texture().map_or(1.0, |occlusion| occlusion.strength()),
        emissive: Vec3::from(material.emissive_factor()) * emissive_strength,
        alpha_mode: alpha_mode(material),
        double_sided: material.double_sided(),
        sheen: sheen::read(material),
        textures: convert_textures(material, textures)?,
    })
}

fn alpha_mode(material: &gltf::Material) -> AlphaMode {
    match material.alpha_mode() {
        gltf::material::AlphaMode::Opaque => AlphaMode::Opaque,
        gltf::material::AlphaMode::Mask => AlphaMode::Mask {
            cutoff: material.alpha_cutoff().unwrap_or(0.5),
        },
        gltf::material::AlphaMode::Blend => AlphaMode::Blend,
    }
}

fn convert_textures(material: &gltf::Material, registry: &mut TextureRegistry) -> Result<MaterialTextures, AssetError> {
    let pbr = material.pbr_metallic_roughness();
    let mut from_info = |info: Option<gltf::texture::Info>, color_space| {
        info.map(|info| slot(registry, &info.texture(), color_space, texture_transform::from_info(&info)))
            .transpose()
    };
    let base_color = from_info(pbr.base_color_texture(), ColorSpace::Srgb)?;
    let metallic_roughness = from_info(pbr.metallic_roughness_texture(), ColorSpace::Linear)?;
    let emissive = from_info(material.emissive_texture(), ColorSpace::Srgb)?;

    let normal = material
        .normal_texture()
        .map(|normal| {
            let uv_transform = texture_transform::from_extension_json(normal.extension_value(texture_transform::EXTENSION_NAME));
            slot(registry, &normal.texture(), ColorSpace::Linear, uv_transform)
        })
        .transpose()?;
    let occlusion = material
        .occlusion_texture()
        .map(|occlusion| {
            let uv_transform = texture_transform::from_extension_json(occlusion.extension_value(texture_transform::EXTENSION_NAME));
            slot(registry, &occlusion.texture(), ColorSpace::Linear, uv_transform)
        })
        .transpose()?;

    Ok(MaterialTextures {
        base_color,
        metallic_roughness,
        normal,
        occlusion,
        emissive,
    })
}

fn slot(
    registry: &mut TextureRegistry,
    texture: &gltf::Texture,
    color_space: ColorSpace,
    uv_transform: UvTransform,
) -> Result<TextureSlot, AssetError> {
    Ok(TextureSlot {
        texture: registry.resolve(texture, color_space)?,
        uv_transform,
    })
}

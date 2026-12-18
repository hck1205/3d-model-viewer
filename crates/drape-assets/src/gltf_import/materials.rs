use drape_core::material::{AlphaMode, Material, MaterialTextures, TextureChannel, TextureSlot};
use drape_core::scene::MaterialId;
use glam::{Vec3, Vec4};

use super::sheen;
use super::texture_references::TextureReference;
use super::textures::TextureRegistry;
use crate::AssetError;

/// The converted materials plus the glTF default material, which primitives
/// that reference no material are drawn with.
#[derive(Debug)]
pub struct ConvertedMaterials {
    pub materials: Vec<Material>,
    pub default: MaterialId,
}

pub fn convert(document: &gltf::Document, textures: &mut TextureRegistry) -> Result<ConvertedMaterials, AssetError> {
    let mut materials = document
        .materials()
        .map(|material| convert_one(&material, textures))
        .collect::<Result<Vec<_>, _>>()?;

    let default = MaterialId(materials.len() as u32);
    materials.push(Material::default());
    Ok(ConvertedMaterials { materials, default })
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
        occlusion_strength: material
            .occlusion_texture()
            .map_or(1.0, |occlusion| occlusion.strength()),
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
    Ok(MaterialTextures {
        base_color: slot(registry, pbr.base_color_texture(), TextureChannel::BaseColor)?,
        metallic_roughness: slot(
            registry,
            pbr.metallic_roughness_texture(),
            TextureChannel::MetallicRoughness,
        )?,
        normal: slot(registry, material.normal_texture(), TextureChannel::Normal)?,
        occlusion: slot(registry, material.occlusion_texture(), TextureChannel::Occlusion)?,
        emissive: slot(registry, material.emissive_texture(), TextureChannel::Emissive)?,
    })
}

fn slot<'a>(
    registry: &mut TextureRegistry,
    reference: Option<impl TextureReference<'a>>,
    channel: TextureChannel,
) -> Result<Option<TextureSlot>, AssetError> {
    reference
        .map(|reference| {
            Ok(TextureSlot {
                texture: registry.resolve(&reference.texture(), channel.color_space())?,
                uv_transform: reference.uv_transform(),
            })
        })
        .transpose()
}

use glam::{Vec3, Vec4};

use super::{AlphaMode, Sheen, TextureSlot};

/// Optional texture maps of a [`Material`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MaterialTextures {
    pub base_color: Option<TextureSlot>,
    /// Green channel: roughness, blue channel: metalness (glTF convention).
    pub metallic_roughness: Option<TextureSlot>,
    pub normal: Option<TextureSlot>,
    pub occlusion: Option<TextureSlot>,
    pub emissive: Option<TextureSlot>,
}

/// Metallic-roughness PBR material extended with fabric-specific layers.
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub name: Option<String>,
    pub base_color: Vec4,
    pub metallic: f32,
    pub roughness: f32,
    pub normal_scale: f32,
    pub occlusion_strength: f32,
    pub emissive: Vec3,
    pub alpha_mode: AlphaMode,
    /// Cloth is a zero-thickness surface: both sides must usually be visible.
    pub double_sided: bool,
    pub sheen: Sheen,
    pub textures: MaterialTextures,
}

impl Default for Material {
    /// The glTF 2.0 default material.
    fn default() -> Self {
        Self {
            name: None,
            base_color: Vec4::ONE,
            metallic: 1.0,
            roughness: 1.0,
            normal_scale: 1.0,
            occlusion_strength: 1.0,
            emissive: Vec3::ZERO,
            alpha_mode: AlphaMode::Opaque,
            double_sided: false,
            sheen: Sheen::NONE,
            textures: MaterialTextures::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_matches_the_gltf_specification() {
        let material = Material::default();
        assert_eq!(material.base_color, Vec4::ONE);
        assert_eq!((material.metallic, material.roughness), (1.0, 1.0));
        assert_eq!(material.emissive, Vec3::ZERO);
        assert!(!material.double_sided);
        assert_eq!(material.sheen, Sheen::NONE);
        assert_eq!(material.textures, MaterialTextures::default());
    }
}

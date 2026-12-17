use bytemuck::{Pod, Zeroable};
use drape_core::material::{AlphaMode, Material, TextureSlot, UvTransform};

/// Alpha test threshold that never discards (alpha is always ≥ 0).
const ALPHA_TEST_DISABLED: f32 = -1.0;

/// Roughness below this aliases badly on fine fabric normal maps.
const MIN_ROUGHNESS: f32 = 0.045;

/// Texture channels in binding order; must match the `*_SLOT` constants in WGSL.
const TEXTURE_SLOT_COUNT: usize = 5;

/// A 2x3 affine UV matrix stored as two 16-byte rows (xyz used).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct GpuUvTransform {
    row0: [f32; 4],
    row1: [f32; 4],
}

impl From<UvTransform> for GpuUvTransform {
    fn from(transform: UvTransform) -> Self {
        let [x_axis, y_axis, translation] = [transform.0.matrix2.x_axis, transform.0.matrix2.y_axis, transform.0.translation];
        Self {
            row0: [x_axis.x, y_axis.x, translation.x, 0.0],
            row1: [x_axis.y, y_axis.y, translation.y, 0.0],
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct MaterialUniforms {
    base_color: [f32; 4],
    emissive: [f32; 4],
    /// rgb: sheen colour, a: sheen roughness.
    sheen: [f32; 4],
    metallic: f32,
    roughness: f32,
    normal_scale: f32,
    occlusion_strength: f32,
    alpha_cutoff: f32,
    has_normal_map: u32,
    _padding: [u32; 2],
    uv_transforms: [GpuUvTransform; TEXTURE_SLOT_COUNT],
}

impl From<&Material> for MaterialUniforms {
    fn from(material: &Material) -> Self {
        Self {
            base_color: material.base_color.to_array(),
            emissive: material.emissive.extend(0.0).to_array(),
            sheen: material.sheen.color.extend(material.sheen.roughness).to_array(),
            metallic: material.metallic,
            roughness: material.roughness.max(MIN_ROUGHNESS),
            normal_scale: material.normal_scale,
            occlusion_strength: material.occlusion_strength,
            alpha_cutoff: alpha_cutoff(material.alpha_mode),
            has_normal_map: u32::from(material.textures.normal.is_some()),
            _padding: [0; 2],
            uv_transforms: uv_transforms(material),
        }
    }
}

fn uv_transforms(material: &Material) -> [GpuUvTransform; TEXTURE_SLOT_COUNT] {
    let maps = &material.textures;
    [maps.base_color, maps.metallic_roughness, maps.normal, maps.occlusion, maps.emissive].map(|slot| {
        slot.map_or(UvTransform::IDENTITY, |slot: TextureSlot| slot.uv_transform)
            .into()
    })
}

fn alpha_cutoff(mode: AlphaMode) -> f32 {
    match mode {
        AlphaMode::Mask { cutoff } => cutoff,
        AlphaMode::Opaque | AlphaMode::Blend => ALPHA_TEST_DISABLED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_wgsl_size() {
        assert_eq!(size_of::<MaterialUniforms>(), 240);
    }

    #[test]
    fn uv_transform_rows_hold_the_affine_matrix() {
        let transform = UvTransform::from_components(glam::Vec2::new(0.5, 0.25), 0.0, glam::Vec2::new(2.0, 3.0));
        let gpu = GpuUvTransform::from(transform);
        assert_eq!(gpu.row0, [2.0, 0.0, 0.5, 0.0]);
        assert_eq!(gpu.row1, [0.0, 3.0, 0.25, 0.0]);
    }

    #[test]
    fn only_masked_materials_alpha_test() {
        assert_eq!(alpha_cutoff(AlphaMode::Mask { cutoff: 0.3 }), 0.3);
        assert_eq!(alpha_cutoff(AlphaMode::Opaque), ALPHA_TEST_DISABLED);
        assert_eq!(alpha_cutoff(AlphaMode::Blend), ALPHA_TEST_DISABLED);
    }
}

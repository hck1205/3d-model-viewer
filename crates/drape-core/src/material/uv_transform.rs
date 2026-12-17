use glam::{Affine2, Vec2};

/// Affine texture-coordinate transform (`KHR_texture_transform`).
///
/// Garment exports use it to tile, offset and rotate fabric patterns
/// (stripes on the bias, a print's repeat size) without re-baking textures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvTransform(pub Affine2);

impl UvTransform {
    pub const IDENTITY: Self = Self(Affine2::IDENTITY);

    /// Builds `translation * rotation * scale` as defined by the glTF
    /// extension, whose rotation turns UVs clockwise.
    pub fn from_components(offset: Vec2, rotation_radians: f32, scale: Vec2) -> Self {
        Self(Affine2::from_translation(offset) * Affine2::from_angle(-rotation_radians) * Affine2::from_scale(scale))
    }

    pub fn apply(&self, uv: Vec2) -> Vec2 {
        self.0.transform_point2(uv)
    }
}

impl Default for UvTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use super::*;

    #[test]
    fn scale_tiles_the_pattern() {
        let tiling = UvTransform::from_components(Vec2::ZERO, 0.0, Vec2::splat(4.0));
        assert_eq!(tiling.apply(Vec2::new(0.5, 0.25)), Vec2::new(2.0, 1.0));
    }

    #[test]
    fn offset_is_applied_after_scale() {
        let transform = UvTransform::from_components(Vec2::new(0.1, 0.2), 0.0, Vec2::splat(2.0));
        assert!(transform.apply(Vec2::ONE).abs_diff_eq(Vec2::new(2.1, 2.2), 1e-6));
    }

    #[test]
    fn rotation_follows_the_gltf_convention() {
        // The specification's rotation matrix maps (1, 0) to (cos r, -sin r).
        let quarter_turn = UvTransform::from_components(Vec2::ZERO, FRAC_PI_2, Vec2::ONE);
        assert!(quarter_turn.apply(Vec2::X).abs_diff_eq(Vec2::new(0.0, -1.0), 1e-6));
    }
}

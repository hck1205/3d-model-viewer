use glam::Vec3;

/// Retro-reflective sheen layer (`KHR_materials_sheen`).
///
/// Sheen is what makes velvet, brushed cotton and fleece read as soft:
/// micro-fibres scatter light back towards grazing view angles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheen {
    pub color: Vec3,
    pub roughness: f32,
}

impl Sheen {
    pub const NONE: Self = Self {
        color: Vec3::ZERO,
        roughness: 0.0,
    };
}

impl Default for Sheen {
    fn default() -> Self {
        Self::NONE
    }
}

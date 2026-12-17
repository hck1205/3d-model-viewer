/// How a material's alpha channel affects coverage.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum AlphaMode {
    #[default]
    Opaque,
    /// Fully opaque or fully transparent, decided per fragment.
    /// Ideal for lace, mesh and perforated fabrics: no sorting needed.
    Mask { cutoff: f32 },
    /// Blended with what is behind; required for sheer fabrics such as chiffon.
    Blend,
}

impl AlphaMode {
    pub fn is_blended(self) -> bool {
        matches!(self, Self::Blend)
    }
}

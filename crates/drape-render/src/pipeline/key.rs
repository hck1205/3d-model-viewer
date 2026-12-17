use drape_core::material::Material;

/// The fixed-function state that distinguishes PBR pipeline variants.
///
/// Alpha-masked materials share the opaque pipeline (the shader discards),
/// so only four variants exist and all are created up front: no pipeline
/// compilation stalls while browsing colorways.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PipelineKey {
    pub blended: bool,
    pub double_sided: bool,
}

impl PipelineKey {
    pub const ALL: [Self; 4] = [
        Self::new(false, false),
        Self::new(false, true),
        Self::new(true, false),
        Self::new(true, true),
    ];

    const fn new(blended: bool, double_sided: bool) -> Self {
        Self { blended, double_sided }
    }

    pub fn for_material(material: &Material) -> Self {
        Self::new(material.alpha_mode.is_blended(), material.double_sided)
    }

    /// Dense index into [`Self::ALL`].
    pub fn index(self) -> usize {
        usize::from(self.blended) * 2 + usize::from(self.double_sided)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_matches_position_in_all() {
        for (position, key) in PipelineKey::ALL.iter().enumerate() {
            assert_eq!(key.index(), position);
        }
    }
}

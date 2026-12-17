use super::MaterialId;

/// Index of a colorway within [`super::Scene::colorways`].
///
/// A colorway is one complete colour/fabric option of the same garment.
/// Switching colorways swaps materials only; geometry is never re-uploaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ColorwayId(pub u32);

/// Which material a primitive uses, by default and per colorway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialBinding {
    pub default: MaterialId,
    pub overrides: Vec<(ColorwayId, MaterialId)>,
}

impl MaterialBinding {
    pub fn single(material: MaterialId) -> Self {
        Self {
            default: material,
            overrides: Vec::new(),
        }
    }

    /// The material to draw with when `colorway` is active.
    pub fn resolve(&self, colorway: Option<ColorwayId>) -> MaterialId {
        colorway
            .and_then(|active| {
                self.overrides
                    .iter()
                    .find(|(id, _)| *id == active)
                    .map(|(_, material)| *material)
            })
            .unwrap_or(self.default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding() -> MaterialBinding {
        MaterialBinding {
            default: MaterialId(0),
            overrides: vec![(ColorwayId(1), MaterialId(7))],
        }
    }

    #[test]
    fn no_active_colorway_uses_default() {
        assert_eq!(binding().resolve(None), MaterialId(0));
    }

    #[test]
    fn overridden_colorway_uses_its_material() {
        assert_eq!(binding().resolve(Some(ColorwayId(1))), MaterialId(7));
    }

    #[test]
    fn colorway_without_override_falls_back_to_default() {
        assert_eq!(binding().resolve(Some(ColorwayId(2))), MaterialId(0));
    }
}

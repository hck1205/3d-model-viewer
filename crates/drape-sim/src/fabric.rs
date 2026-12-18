use std::fmt;
use std::str::FromStr;

/// Mechanical properties of a fabric.
///
/// Stiffness is given as XPBD *compliance* (inverse stiffness, m/N): zero is
/// perfectly rigid. Compliance is a physical quantity, so the same fabric
/// behaves the same regardless of mesh resolution or time step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fabric {
    /// Mass per area, in kg/m² (typical apparel: 0.05–0.5).
    pub areal_density: f32,
    /// Resistance to stretching along the weave. Woven fabric barely stretches.
    pub stretch_compliance: f32,
    /// Resistance to folding. Low for silk (fluid drape), high for denim.
    pub bend_compliance: f32,
    /// Coulomb friction against the body.
    pub friction: f32,
}

/// Ready-made fabrics covering the range from fluid to stiff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FabricPreset {
    Silk,
    Cotton,
    Denim,
}

impl FabricPreset {
    pub const ALL: [Self; 3] = [Self::Silk, Self::Cotton, Self::Denim];

    pub fn fabric(self) -> Fabric {
        match self {
            Self::Silk => Fabric {
                areal_density: 0.08,
                stretch_compliance: 1e-6,
                bend_compliance: 0.5,
                friction: 0.2,
            },
            Self::Cotton => Fabric {
                areal_density: 0.18,
                stretch_compliance: 1e-7,
                bend_compliance: 0.05,
                friction: 0.5,
            },
            Self::Denim => Fabric {
                areal_density: 0.4,
                stretch_compliance: 1e-8,
                bend_compliance: 0.002,
                friction: 0.6,
            },
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Silk => "silk",
            Self::Cotton => "cotton",
            Self::Denim => "denim",
        }
    }

    /// The next preset, wrapping around.
    #[must_use]
    pub fn next(self) -> Self {
        let index = Self::ALL.iter().position(|&preset| preset == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }
}

impl fmt::Display for FabricPreset {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// A fabric name that matches no [`FabricPreset`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownFabric(pub String);

impl fmt::Display for UnknownFabric {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<_> = FabricPreset::ALL.iter().map(|preset| preset.name()).collect();
        write!(
            formatter,
            "unknown fabric \"{}\" (expected one of: {})",
            self.0,
            names.join(", ")
        )
    }
}

impl std::error::Error for UnknownFabric {}

impl FromStr for FabricPreset {
    type Err = UnknownFabric;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|preset| preset.name().eq_ignore_ascii_case(text))
            .ok_or_else(|| UnknownFabric(text.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_order_from_fluid_to_stiff() {
        let [silk, cotton, denim] = FabricPreset::ALL.map(FabricPreset::fabric);
        assert!(silk.bend_compliance > cotton.bend_compliance);
        assert!(cotton.bend_compliance > denim.bend_compliance);
        assert!(silk.areal_density < denim.areal_density);
    }

    #[test]
    fn names_round_trip_case_insensitively() {
        for preset in FabricPreset::ALL {
            assert_eq!(preset.name().parse(), Ok(preset));
            assert_eq!(preset.name().to_uppercase().parse(), Ok(preset));
        }
    }

    #[test]
    fn unknown_names_list_the_alternatives() {
        let error = "wool".parse::<FabricPreset>().unwrap_err();
        assert_eq!(
            error.to_string(),
            "unknown fabric \"wool\" (expected one of: silk, cotton, denim)"
        );
    }

    #[test]
    fn next_cycles_through_every_preset() {
        let mut preset = FabricPreset::Silk;
        let visited: Vec<_> = (0..3)
            .map(|_| {
                preset = preset.next();
                preset
            })
            .collect();
        assert_eq!(visited, [FabricPreset::Cotton, FabricPreset::Denim, FabricPreset::Silk]);
    }
}

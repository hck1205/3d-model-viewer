use std::fmt;
use std::str::FromStr;

use drape_sim::FabricPreset;

/// Garments the drape demo can put on the mannequin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DemoGarment {
    /// A square of fabric with a neck opening, dropped onto the shoulders.
    Poncho,
    /// Front and back pattern pieces sewn together on the body.
    SleevelessTop,
}

impl DemoGarment {
    pub const ALL: [Self; 2] = [Self::Poncho, Self::SleevelessTop];

    pub fn name(self) -> &'static str {
        match self {
            Self::Poncho => "poncho",
            Self::SleevelessTop => "top",
        }
    }

    /// The next garment, wrapping around.
    #[must_use]
    pub fn next(self) -> Self {
        let index = Self::ALL.iter().position(|&garment| garment == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }
}

impl fmt::Display for DemoGarment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// A garment name that matches no [`DemoGarment`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown garment \"{0}\" (expected one of: poncho, top)")]
pub struct UnknownGarment(pub String);

impl FromStr for DemoGarment {
    type Err = UnknownGarment;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|garment| garment.name().eq_ignore_ascii_case(text))
            .ok_or_else(|| UnknownGarment(text.to_owned()))
    }
}

/// What the drape demo shows: which garment, in which fabric.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DrapeDemo {
    pub garment: DemoGarment,
    pub fabric: FabricPreset,
}

impl DrapeDemo {
    pub fn new(garment: DemoGarment, fabric: FabricPreset) -> Self {
        Self { garment, fabric }
    }

    /// The same garment in the next fabric.
    #[must_use]
    pub fn with_next_fabric(self) -> Self {
        Self {
            fabric: self.fabric.next(),
            ..self
        }
    }

    /// The next garment in the same fabric.
    #[must_use]
    pub fn with_next_garment(self) -> Self {
        Self {
            garment: self.garment.next(),
            ..self
        }
    }
}

impl Default for DrapeDemo {
    fn default() -> Self {
        Self::new(DemoGarment::SleevelessTop, FabricPreset::Cotton)
    }
}

impl fmt::Display for DrapeDemo {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.fabric, self.garment)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for garment in DemoGarment::ALL {
            assert_eq!(garment.name().parse(), Ok(garment));
        }
        assert_eq!("TOP".parse(), Ok(DemoGarment::SleevelessTop));
    }

    #[test]
    fn unknown_names_list_the_alternatives() {
        let error = "dress".parse::<DemoGarment>().unwrap_err();
        assert_eq!(
            error.to_string(),
            "unknown garment \"dress\" (expected one of: poncho, top)"
        );
    }

    #[test]
    fn next_cycles_through_every_garment() {
        assert_eq!(DemoGarment::Poncho.next(), DemoGarment::SleevelessTop);
        assert_eq!(DemoGarment::SleevelessTop.next(), DemoGarment::Poncho);
    }

    #[test]
    fn switching_one_choice_keeps_the_other() {
        let demo = DrapeDemo::new(DemoGarment::Poncho, FabricPreset::Silk);
        assert_eq!(
            demo.with_next_fabric(),
            DrapeDemo::new(DemoGarment::Poncho, FabricPreset::Silk.next())
        );
        assert_eq!(
            demo.with_next_garment(),
            DrapeDemo::new(DemoGarment::SleevelessTop, FabricPreset::Silk)
        );
    }

    #[test]
    fn displays_fabric_then_garment() {
        assert_eq!(
            DrapeDemo::new(DemoGarment::SleevelessTop, FabricPreset::Silk).to_string(),
            "silk top"
        );
    }
}

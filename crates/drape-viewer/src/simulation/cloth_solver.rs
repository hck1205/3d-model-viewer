use std::fmt;
use std::str::FromStr;

/// Where the cloth simulation runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ClothSolver {
    /// Compute shaders on the renderer's device; vertices never leave the GPU.
    #[default]
    Gpu,
    /// The reference solver on the CPU; vertices are uploaded every frame.
    Cpu,
}

impl ClothSolver {
    pub const ALL: [Self; 2] = [Self::Gpu, Self::Cpu];

    pub fn name(self) -> &'static str {
        match self {
            Self::Gpu => "gpu",
            Self::Cpu => "cpu",
        }
    }

    /// The other solver.
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::Gpu => Self::Cpu,
            Self::Cpu => Self::Gpu,
        }
    }
}

impl fmt::Display for ClothSolver {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// A solver name that matches no [`ClothSolver`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown cloth solver \"{0}\" (expected one of: gpu, cpu)")]
pub struct UnknownSolver(pub String);

impl FromStr for ClothSolver {
    type Err = UnknownSolver;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|solver| solver.name().eq_ignore_ascii_case(text))
            .ok_or_else(|| UnknownSolver(text.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for solver in ClothSolver::ALL {
            assert_eq!(solver.name().parse::<ClothSolver>(), Ok(solver));
        }
        assert_eq!("GPU".parse::<ClothSolver>(), Ok(ClothSolver::Gpu));
        assert!("tpu".parse::<ClothSolver>().is_err());
    }

    #[test]
    fn other_swaps_and_swaps_back() {
        assert_eq!(ClothSolver::Gpu.other(), ClothSolver::Cpu);
        assert_eq!(ClothSolver::Gpu.other().other(), ClothSolver::Gpu);
    }
}

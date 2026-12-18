//! Small-step XPBD: integrate, satisfy constraints, resolve contacts, repeat.

mod coloring;
mod contacts;
mod distance;
mod fixed_step;
mod particles;
mod phase;
mod progress;
mod rest_detector;
mod simulation;
mod stitches;

pub use distance::{DistanceConstraints, Link};
pub use fixed_step::FixedStep;
pub use progress::{SimulationProgress, StepForces};
pub use rest_detector::RestCheck;
pub use simulation::{ClothSimulation, SimulationParts};
pub use stitches::Stitches;

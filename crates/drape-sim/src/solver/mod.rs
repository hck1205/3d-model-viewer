//! Small-step XPBD: integrate, satisfy constraints, resolve contacts, repeat.

mod contacts;
mod distance;
mod fixed_step;
mod particles;
mod rest_detector;
mod simulation;

pub use fixed_step::FixedStep;
pub use simulation::ClothSimulation;

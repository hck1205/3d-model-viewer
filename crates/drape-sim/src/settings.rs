use glam::Vec3;

/// Solver parameters that do not depend on the fabric.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimulationSettings {
    /// Acceleration applied to every free particle, in m/s².
    pub gravity: Vec3,
    /// Substeps per [`step`](crate::ClothSimulation::step). More substeps
    /// make stiff fabric stiffer and contacts more robust, at linear cost.
    pub substeps: u32,
    /// Fraction of velocity lost per second to air resistance.
    pub air_damping: f32,
    /// Distance kept between the cloth and the body, in metres.
    /// Prevents the body from showing through the fabric.
    pub thickness: f32,
    /// The cloth counts as settled once no particle is faster than this (m/s)…
    pub rest_speed: f32,
    /// …for this many seconds in a row.
    pub rest_duration: f32,
    /// Simulation stops after this many seconds even if it never settles.
    pub max_duration: f32,
}

impl Default for SimulationSettings {
    fn default() -> Self {
        Self {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            substeps: 15,
            air_damping: 0.4,
            thickness: 0.008,
            rest_speed: 0.02,
            rest_duration: 0.5,
            max_duration: 20.0,
        }
    }
}

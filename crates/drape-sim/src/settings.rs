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
    /// Seconds over which gravity fades in once draping starts (after
    /// sewing, if any), so the cloth does not jolt; zero applies it at once.
    pub gravity_ramp: f32,
    /// How fast a seam's two sides may approach each other, in m/s. Fast
    /// enough that seams shut (in a few hundredths of a second) before the
    /// pieces can sag around the body, slow enough that a seam vertex moves
    /// only a few millimetres per substep: bigger jumps outrun the stretch
    /// constraints and pull cloth through thin limbs, leaving it caught
    /// around them in a tangle that never comes to rest.
    pub seam_closing_speed: f32,
    /// Air damping while seams are being sewn: high, so that sewing is
    /// quasi-static and leaves no momentum behind. Gravity is off meanwhile.
    pub sewing_damping: f32,
    /// Sewing ends after this many seconds even if a seam is still open.
    pub max_sewing_time: f32,
    /// Distance kept between the cloth and the body, in metres.
    /// Prevents the body from showing through the fabric.
    pub thickness: f32,
    /// The cloth counts as settled once no particle has moved faster than
    /// this (m/s), on average…
    pub rest_speed: f32,
    /// …over a window of this many seconds.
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
            gravity_ramp: 0.3,
            seam_closing_speed: 30.0,
            sewing_damping: 20.0,
            max_sewing_time: 1.0,
            thickness: 0.008,
            rest_speed: 0.02,
            rest_duration: 0.5,
            max_duration: 20.0,
        }
    }
}

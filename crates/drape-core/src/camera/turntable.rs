/// Automatic rotation around the garment, as on a display turntable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turntable {
    pub enabled: bool,
    pub radians_per_second: f32,
}

impl Turntable {
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    /// Yaw to add for a frame lasting `dt_seconds`.
    pub fn yaw_delta(&self, dt_seconds: f32) -> f32 {
        if self.enabled {
            self.radians_per_second * dt_seconds
        } else {
            0.0
        }
    }
}

impl Default for Turntable {
    /// One revolution every 20 seconds.
    fn default() -> Self {
        Self {
            enabled: false,
            radians_per_second: std::f32::consts::TAU / 20.0,
        }
    }
}

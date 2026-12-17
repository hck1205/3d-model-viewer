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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_turntable_does_not_turn() {
        assert_eq!(Turntable::default().yaw_delta(1.0), 0.0);
    }

    #[test]
    fn enabled_turntable_turns_at_its_speed() {
        let mut turntable = Turntable::default();
        turntable.toggle();
        assert!((turntable.yaw_delta(20.0) - std::f32::consts::TAU).abs() < 1e-5);
    }

    #[test]
    fn toggle_flips_the_state() {
        let mut turntable = Turntable::default();
        turntable.toggle();
        turntable.toggle();
        assert!(!turntable.enabled);
    }
}

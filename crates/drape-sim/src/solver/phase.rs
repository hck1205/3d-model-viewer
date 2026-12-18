use crate::SimulationSettings;

/// Where a simulation is in its two phases: sewing, while seams are drawn
/// closed without gravity, then draping, with gravity fading in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Phase {
    elapsed: f32,
    /// When draping began; `None` while sewing.
    draping_since: Option<f32>,
}

impl Phase {
    /// Sewing first when there is something to sew, draping at once otherwise.
    pub fn start(sews: bool) -> Self {
        Self {
            elapsed: 0.0,
            draping_since: (!sews).then_some(0.0),
        }
    }

    pub fn is_sewing(&self) -> bool {
        self.draping_since.is_none()
    }

    /// Fraction of full gravity now: none while sewing, then rising
    /// linearly to one over `gravity_ramp` seconds.
    pub fn gravity_scale(&self, settings: &SimulationSettings) -> f32 {
        let Some(start) = self.draping_since else {
            return 0.0;
        };
        if settings.gravity_ramp > 0.0 {
            ((self.elapsed - start) / settings.gravity_ramp).min(1.0)
        } else {
            1.0
        }
    }

    pub fn damping(&self, settings: &SimulationSettings) -> f32 {
        if self.is_sewing() {
            settings.sewing_damping
        } else {
            settings.air_damping
        }
    }

    /// Records a step of `dt` seconds. Sewing ends once `seams_closed`
    /// (asked only while sewing) says so, or once it has run too long.
    pub fn advance(&mut self, dt: f32, settings: &SimulationSettings, seams_closed: impl FnOnce() -> bool) {
        self.elapsed += dt;
        if self.is_sewing() && (self.elapsed >= settings.max_sewing_time || seams_closed()) {
            self.draping_since = Some(self.elapsed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> SimulationSettings {
        SimulationSettings {
            gravity_ramp: 0.5,
            max_sewing_time: 1.0,
            ..SimulationSettings::default()
        }
    }

    #[test]
    fn nothing_to_sew_drapes_at_once() {
        let phase = Phase::start(false);
        assert!(!phase.is_sewing());
        assert_eq!(phase.damping(&settings()), settings().air_damping);
    }

    #[test]
    fn sewing_has_no_gravity_and_heavy_damping() {
        let phase = Phase::start(true);
        assert!(phase.is_sewing());
        assert_eq!(phase.gravity_scale(&settings()), 0.0);
        assert_eq!(phase.damping(&settings()), settings().sewing_damping);
    }

    #[test]
    fn closed_seams_end_sewing_and_gravity_ramps_in() {
        let mut phase = Phase::start(true);
        phase.advance(0.1, &settings(), || false);
        assert!(phase.is_sewing());
        phase.advance(0.1, &settings(), || true);
        assert!(!phase.is_sewing());
        assert_eq!(phase.gravity_scale(&settings()), 0.0);
        phase.advance(0.25, &settings(), || true);
        assert!((phase.gravity_scale(&settings()) - 0.5).abs() < 1e-6);
        phase.advance(1.0, &settings(), || true);
        assert_eq!(phase.gravity_scale(&settings()), 1.0);
    }

    #[test]
    fn sewing_gives_up_after_the_time_limit() {
        let mut phase = Phase::start(true);
        for _ in 0..10 {
            phase.advance(0.1, &settings(), || false);
        }
        assert!(!phase.is_sewing());
    }

    #[test]
    fn without_a_ramp_gravity_is_full_at_once() {
        let settings = SimulationSettings {
            gravity_ramp: 0.0,
            ..settings()
        };
        assert_eq!(Phase::start(false).gravity_scale(&settings), 1.0);
    }
}

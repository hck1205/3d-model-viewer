use glam::Vec3A;

use super::phase::Phase;
use super::rest_detector::{RestCheck, RestDetector};
use crate::SimulationSettings;

/// How far a simulation has come: sewing or draping, and whether it has
/// settled. Every solver backend steps one, so they all sew, drape and stop
/// alike; only how they measure the cloth differs.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulationProgress {
    sews: bool,
    phase: Phase,
    rest: RestDetector,
}

/// Gravity and velocity damping for one step, as the current phase wants them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepForces {
    pub gravity: Vec3A,
    /// Fraction of velocity lost per second.
    pub damping: f32,
}

impl SimulationProgress {
    /// Sewing first if `sews`, draping at once otherwise.
    pub fn new(settings: &SimulationSettings, sews: bool) -> Self {
        Self {
            sews,
            phase: Phase::start(sews),
            rest: RestDetector::new(settings.rest_speed, settings.rest_duration, settings.max_duration),
        }
    }

    /// True while seams are still being drawn closed.
    pub fn is_sewing(&self) -> bool {
        self.phase.is_sewing()
    }

    /// True once the cloth has settled (or the time limit has passed).
    pub fn is_at_rest(&self) -> bool {
        self.rest.is_at_rest()
    }

    /// What the next step should apply.
    pub fn forces(&self, settings: &SimulationSettings) -> StepForces {
        StepForces {
            gravity: Vec3A::from(settings.gravity) * self.phase.gravity_scale(settings),
            damping: self.phase.damping(settings),
        }
    }

    /// Records a finished step of `dt` seconds and says what to do about rest.
    /// Rest is judged only once the garment hangs freely, not while sewing;
    /// sewing ends once `seams_closed` (asked only while sewing) says so.
    pub fn finish_step(
        &mut self,
        dt: f32,
        settings: &SimulationSettings,
        seams_closed: impl FnOnce() -> bool,
    ) -> RestCheck {
        let rest_check = if self.is_sewing() {
            RestCheck::Continue
        } else {
            self.rest.advance(dt)
        };
        self.phase.advance(dt, settings, seams_closed);
        rest_check
    }

    /// Answers a [`RestCheck::MeasureAndSnapshot`]: no particle ended up
    /// farther than `max_displacement` metres from where the window of
    /// `seconds` started.
    pub fn conclude_rest_window(&mut self, max_displacement: f32, seconds: f32) {
        self.rest.conclude(max_displacement, seconds);
    }

    /// Back to the start: sewing (if there is anything to sew), not at rest.
    pub fn reset(&mut self) {
        self.phase = Phase::start(self.sews);
        self.rest.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.1;

    fn settings() -> SimulationSettings {
        SimulationSettings {
            gravity_ramp: 0.0,
            rest_speed: 0.1,
            rest_duration: 0.2,
            max_sewing_time: 10.0,
            ..SimulationSettings::default()
        }
    }

    #[test]
    fn rest_is_not_watched_while_sewing() {
        let mut progress = SimulationProgress::new(&settings(), true);
        for _ in 0..5 {
            assert_eq!(progress.finish_step(DT, &settings(), || false), RestCheck::Continue);
        }
        assert!(progress.is_sewing());
    }

    #[test]
    fn closed_seams_start_draping_and_then_the_rest_watch() {
        let mut progress = SimulationProgress::new(&settings(), true);
        assert_eq!(progress.forces(&settings()).gravity, Vec3A::ZERO);
        assert_eq!(progress.finish_step(DT, &settings(), || true), RestCheck::Continue);
        assert!(!progress.is_sewing());
        assert_eq!(progress.forces(&settings()).gravity, Vec3A::from(settings().gravity));
        assert_eq!(progress.finish_step(DT, &settings(), || true), RestCheck::Snapshot);
    }

    #[test]
    fn a_still_window_brings_rest_and_reset_takes_it_away() {
        let mut progress = SimulationProgress::new(&settings(), false);
        let window = loop {
            if let RestCheck::MeasureAndSnapshot { seconds } = progress.finish_step(DT, &settings(), || true) {
                break seconds;
            }
        };
        progress.conclude_rest_window(0.0, window);
        assert!(progress.is_at_rest());
        progress.reset();
        assert!(!progress.is_at_rest());
    }

    #[test]
    fn reset_sews_again() {
        let mut progress = SimulationProgress::new(&settings(), true);
        progress.finish_step(DT, &settings(), || true);
        progress.reset();
        assert!(progress.is_sewing());
    }
}

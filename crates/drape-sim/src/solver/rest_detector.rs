use glam::Vec3A;

/// Decides when the cloth has stopped moving, so front-ends can stop
/// simulating and rendering.
///
/// Motion is judged by net displacement over a window of `window` seconds,
/// not by instantaneous speed: free-hanging edges of stiff fabric keep a
/// sub-millimetre tremor that a speed check reads as motion forever, while
/// net displacement shows the cloth has visually come to rest.
///
/// The detector only keeps time and judges; the solver measures. It keeps
/// the positions a window starts from and, when asked, reports how far the
/// farthest particle has moved since — on the GPU that report arrives a few
/// frames later, which is why the two halves are separate.
#[derive(Debug, Clone, PartialEq)]
pub struct RestDetector {
    rest_speed: f32,
    window: f32,
    max_duration: f32,
    window_open: bool,
    window_elapsed: f32,
    elapsed: f32,
    settled: bool,
}

/// What the solver should do with the positions after a step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RestCheck {
    Continue,
    /// Keep the current positions as the start of a window.
    Snapshot,
    /// A window of `seconds` has ended: conclude it with the largest
    /// displacement since the snapshot
    /// ([`SimulationProgress::conclude_rest_window`](super::SimulationProgress::conclude_rest_window)),
    /// then take a new snapshot.
    MeasureAndSnapshot {
        seconds: f32,
    },
}

impl RestDetector {
    /// At rest once no particle moved faster than `rest_speed` on average
    /// over a whole `window`, or after `max_duration` regardless.
    pub fn new(rest_speed: f32, window: f32, max_duration: f32) -> Self {
        Self {
            rest_speed,
            window,
            max_duration,
            window_open: false,
            window_elapsed: 0.0,
            elapsed: 0.0,
            settled: false,
        }
    }

    /// Records a step of `dt` seconds.
    pub fn advance(&mut self, dt: f32) -> RestCheck {
        self.elapsed += dt;
        if !self.window_open {
            self.window_open = true;
            return RestCheck::Snapshot;
        }
        self.window_elapsed += dt;
        if self.window_elapsed < self.window {
            return RestCheck::Continue;
        }
        let seconds = self.window_elapsed;
        self.window_elapsed = 0.0;
        RestCheck::MeasureAndSnapshot { seconds }
    }

    /// Judges a window of `seconds` in which no particle ended up farther
    /// than `max_displacement` metres from where it started.
    pub fn conclude(&mut self, max_displacement: f32, seconds: f32) {
        self.settled = max_displacement < self.rest_speed * seconds;
    }

    pub fn is_at_rest(&self) -> bool {
        self.settled || self.elapsed >= self.max_duration
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.rest_speed, self.window, self.max_duration);
    }
}

/// How far the farthest particle has moved from `before` to `after`.
pub fn max_displacement(before: &[Vec3A], after: &[Vec3A]) -> f32 {
    before
        .iter()
        .zip(after)
        .map(|(a, b)| a.distance_squared(*b))
        .fold(0.0, f32::max)
        .sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.1;

    /// A detector watching one particle, measured on the CPU.
    struct Watch {
        detector: RestDetector,
        position: Vec3A,
        window_start: Vec3A,
    }

    impl Watch {
        fn new() -> Self {
            Self {
                detector: RestDetector::new(0.1, 0.5, 10.0),
                position: Vec3A::ZERO,
                window_start: Vec3A::ZERO,
            }
        }

        fn step_to(&mut self, position: Vec3A) {
            self.position = position;
            match self.detector.advance(DT) {
                RestCheck::Continue => {}
                RestCheck::Snapshot => self.window_start = position,
                RestCheck::MeasureAndSnapshot { seconds } => {
                    let moved = max_displacement(&[self.window_start], &[position]);
                    self.detector.conclude(moved, seconds);
                    self.window_start = position;
                }
            }
        }

        /// `steps` steps in which the particle moves `per_step` metres.
        fn run(&mut self, per_step: f32, steps: usize) {
            for _ in 0..steps {
                self.step_to(self.position + Vec3A::X * per_step);
            }
        }
    }

    #[test]
    fn rests_after_a_whole_window_of_slow_motion() {
        let mut watch = Watch::new();
        watch.run(0.001, 5);
        assert!(!watch.detector.is_at_rest(), "the first step only opens the window");
        watch.run(0.001, 5);
        assert!(watch.detector.is_at_rest());
    }

    #[test]
    fn steady_motion_is_not_rest() {
        let mut watch = Watch::new();
        watch.run(0.05, 30);
        assert!(!watch.detector.is_at_rest());
    }

    #[test]
    fn trembling_in_place_counts_as_rest() {
        let mut watch = Watch::new();
        for step in 0..20 {
            // ±5 mm every step: fast, but going nowhere.
            watch.step_to(Vec3A::X * if step % 2 == 0 { 0.005 } else { -0.005 });
        }
        assert!(watch.detector.is_at_rest());
    }

    #[test]
    fn windows_open_then_close_every_window_length() {
        let mut detector = RestDetector::new(0.1, 0.5, 10.0);
        let checks: Vec<RestCheck> = (0..7).map(|_| detector.advance(DT)).collect();
        assert_eq!(checks[0], RestCheck::Snapshot);
        assert!(checks[1..5].iter().all(|check| *check == RestCheck::Continue));
        assert!(matches!(checks[5], RestCheck::MeasureAndSnapshot { seconds } if (seconds - 0.5).abs() < 1e-6));
        assert_eq!(checks[6], RestCheck::Continue);
    }

    #[test]
    fn gives_up_after_the_time_limit() {
        let mut watch = Watch::new();
        watch.run(1.0, 100);
        assert!(watch.detector.is_at_rest());
    }

    #[test]
    fn reset_starts_over() {
        let mut watch = Watch::new();
        watch.run(0.0, 20);
        watch.detector.reset();
        assert!(!watch.detector.is_at_rest());
        assert_eq!(watch.detector.advance(DT), RestCheck::Snapshot);
    }
}

/// Converts absolute timestamps into per-frame time steps.
///
/// Timestamps come from the platform (`Instant` natively,
/// `requestAnimationFrame` on the web), keeping this type portable.
#[derive(Debug, Default)]
pub struct FrameTimer {
    last_seconds: Option<f64>,
}

impl FrameTimer {
    /// Longer gaps (hidden tab, window drag, breakpoint) are clamped so
    /// animation does not jump when rendering resumes.
    pub const MAX_STEP_SECONDS: f32 = 0.1;

    /// Forgets the previous timestamp, so the next tick reports zero.
    /// Call when rendering resumes after an idle period.
    pub fn reset(&mut self) {
        self.last_seconds = None;
    }

    /// Seconds elapsed since the previous call; zero on the first call.
    pub fn tick(&mut self, now_seconds: f64) -> f32 {
        let step = self.last_seconds.map_or(0.0, |last| (now_seconds - last).max(0.0));
        self.last_seconds = Some(now_seconds);
        (step as f32).min(Self::MAX_STEP_SECONDS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_tick_is_zero() {
        assert_eq!(FrameTimer::default().tick(42.0), 0.0);
    }

    #[test]
    fn reports_elapsed_time_between_ticks() {
        let mut timer = FrameTimer::default();
        timer.tick(1.0);
        assert!((timer.tick(1.016) - 0.016).abs() < 1e-6);
    }

    #[test]
    fn reset_makes_the_next_tick_zero() {
        let mut timer = FrameTimer::default();
        timer.tick(1.0);
        timer.reset();
        assert_eq!(timer.tick(9.0), 0.0);
    }

    #[test]
    fn long_pauses_are_clamped() {
        let mut timer = FrameTimer::default();
        timer.tick(0.0);
        assert_eq!(timer.tick(30.0), FrameTimer::MAX_STEP_SECONDS);
    }

    #[test]
    fn time_going_backwards_yields_zero() {
        let mut timer = FrameTimer::default();
        timer.tick(5.0);
        assert_eq!(timer.tick(4.0), 0.0);
    }
}

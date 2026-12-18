/// Decides when the cloth has stopped moving, so front-ends can stop
/// simulating and rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct RestDetector {
    rest_speed: f32,
    rest_duration: f32,
    max_duration: f32,
    calm_for: f32,
    elapsed: f32,
}

impl RestDetector {
    pub fn new(rest_speed: f32, rest_duration: f32, max_duration: f32) -> Self {
        Self {
            rest_speed,
            rest_duration,
            max_duration,
            calm_for: 0.0,
            elapsed: 0.0,
        }
    }

    /// Records a step of `dt` seconds whose fastest particle moved at `max_speed`.
    pub fn observe(&mut self, max_speed: f32, dt: f32) {
        self.elapsed += dt;
        self.calm_for = if max_speed < self.rest_speed { self.calm_for + dt } else { 0.0 };
    }

    pub fn is_at_rest(&self) -> bool {
        self.calm_for >= self.rest_duration || self.elapsed >= self.max_duration
    }

    pub fn reset(&mut self) {
        self.calm_for = 0.0;
        self.elapsed = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detector() -> RestDetector {
        RestDetector::new(0.1, 0.5, 10.0)
    }

    #[test]
    fn rests_after_staying_slow_long_enough() {
        let mut detector = detector();
        detector.observe(0.05, 0.4);
        assert!(!detector.is_at_rest());
        detector.observe(0.05, 0.1);
        assert!(detector.is_at_rest());
    }

    #[test]
    fn any_fast_step_restarts_the_calm_period() {
        let mut detector = detector();
        detector.observe(0.05, 0.4);
        detector.observe(1.0, 0.1);
        detector.observe(0.05, 0.4);
        assert!(!detector.is_at_rest());
    }

    #[test]
    fn gives_up_after_the_time_limit() {
        let mut detector = detector();
        for _ in 0..100 {
            detector.observe(5.0, 0.1);
        }
        assert!(detector.is_at_rest());
    }

    #[test]
    fn reset_starts_over() {
        let mut detector = detector();
        detector.observe(0.0, 1.0);
        detector.reset();
        assert!(!detector.is_at_rest());
    }
}

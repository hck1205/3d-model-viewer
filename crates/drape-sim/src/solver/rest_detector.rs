use glam::Vec3A;

/// Decides when the cloth has stopped moving, so front-ends can stop
/// simulating and rendering.
///
/// Motion is judged by net displacement over a window of `window` seconds,
/// not by instantaneous speed: free-hanging edges of stiff fabric keep a
/// sub-millimetre tremor that a speed check reads as motion forever, while
/// net displacement shows the cloth has visually come to rest.
#[derive(Debug, Clone, PartialEq)]
pub struct RestDetector {
    rest_speed: f32,
    window: f32,
    max_duration: f32,
    window_start: Vec<Vec3A>,
    window_elapsed: f32,
    elapsed: f32,
    settled: bool,
}

impl RestDetector {
    /// At rest once no particle moved faster than `rest_speed` on average
    /// over a whole `window`, or after `max_duration` regardless.
    pub fn new(rest_speed: f32, window: f32, max_duration: f32) -> Self {
        Self {
            rest_speed,
            window,
            max_duration,
            window_start: Vec::new(),
            window_elapsed: 0.0,
            elapsed: 0.0,
            settled: false,
        }
    }

    /// Records the `positions` reached after a step of `dt` seconds.
    pub fn observe(&mut self, positions: &[Vec3A], dt: f32) {
        self.elapsed += dt;
        self.window_elapsed += dt;
        if self.window_start.len() != positions.len() {
            self.start_window(positions);
            return;
        }
        if self.window_elapsed >= self.window {
            self.settled = max_distance(&self.window_start, positions) < self.rest_speed * self.window_elapsed;
            self.start_window(positions);
        }
    }

    pub fn is_at_rest(&self) -> bool {
        self.settled || self.elapsed >= self.max_duration
    }

    pub fn reset(&mut self) {
        self.window_start.clear();
        self.window_elapsed = 0.0;
        self.elapsed = 0.0;
        self.settled = false;
    }

    fn start_window(&mut self, positions: &[Vec3A]) {
        self.window_start.clear();
        self.window_start.extend_from_slice(positions);
        self.window_elapsed = 0.0;
    }
}

fn max_distance(before: &[Vec3A], after: &[Vec3A]) -> f32 {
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

    fn detector() -> RestDetector {
        RestDetector::new(0.1, 0.5, 10.0)
    }

    /// Feeds `steps` steps in which the single particle moves `per_step` metres.
    fn run(detector: &mut RestDetector, position: &mut Vec3A, per_step: f32, steps: usize) {
        for _ in 0..steps {
            position.x += per_step;
            detector.observe(&[*position], DT);
        }
    }

    #[test]
    fn rests_after_a_whole_window_of_slow_motion() {
        let (mut detector, mut position) = (detector(), Vec3A::ZERO);
        run(&mut detector, &mut position, 0.001, 5);
        assert!(!detector.is_at_rest(), "the first observation only opens the window");
        run(&mut detector, &mut position, 0.001, 5);
        assert!(detector.is_at_rest());
    }

    #[test]
    fn steady_motion_is_not_rest() {
        let (mut detector, mut position) = (detector(), Vec3A::ZERO);
        run(&mut detector, &mut position, 0.05, 30);
        assert!(!detector.is_at_rest());
    }

    #[test]
    fn trembling_in_place_counts_as_rest() {
        let (mut detector, mut position) = (detector(), Vec3A::ZERO);
        for step in 0..20 {
            // ±5 mm every step: fast, but going nowhere.
            position.x = if step % 2 == 0 { 0.005 } else { -0.005 };
            detector.observe(&[position], DT);
        }
        assert!(detector.is_at_rest());
    }

    #[test]
    fn gives_up_after_the_time_limit() {
        let (mut detector, mut position) = (detector(), Vec3A::ZERO);
        run(&mut detector, &mut position, 1.0, 100);
        assert!(detector.is_at_rest());
    }

    #[test]
    fn reset_starts_over() {
        let (mut detector, mut position) = (detector(), Vec3A::ZERO);
        run(&mut detector, &mut position, 0.0, 20);
        detector.reset();
        assert!(!detector.is_at_rest());
    }
}

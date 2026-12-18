/// Converts variable frame times into a whole number of fixed simulation steps.
///
/// A fixed step keeps the simulation deterministic and stable regardless of
/// the display's refresh rate. After a long stall (a hidden tab, a debugger)
/// the backlog is dropped rather than simulated, so the app never spirals.
#[derive(Debug, Clone, PartialEq)]
pub struct FixedStep {
    step: f32,
    max_steps_per_frame: u32,
    accumulated: f32,
}

impl FixedStep {
    pub fn new(step: f32, max_steps_per_frame: u32) -> Self {
        Self {
            step,
            max_steps_per_frame,
            accumulated: 0.0,
        }
    }

    /// Seconds simulated by each step.
    pub fn interval(&self) -> f32 {
        self.step
    }

    /// Adds `elapsed` seconds and returns how many steps to run now.
    pub fn advance(&mut self, elapsed: f32) -> u32 {
        self.accumulated += elapsed.max(0.0);
        let due = (self.accumulated / self.step) as u32;
        self.accumulated -= due as f32 * self.step;
        if due > self.max_steps_per_frame {
            self.accumulated = 0.0;
        }
        due.min(self.max_steps_per_frame)
    }

    pub fn reset(&mut self) {
        self.accumulated = 0.0;
    }
}

impl Default for FixedStep {
    /// 60 steps per second, at most 4 per frame.
    fn default() -> Self {
        Self::new(1.0 / 60.0, 4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_steps_are_due_and_the_remainder_carries_over() {
        let mut clock = FixedStep::new(0.1, 10);
        assert_eq!(clock.advance(0.25), 2);
        assert_eq!(clock.advance(0.06), 1);
    }

    #[test]
    fn short_frames_accumulate() {
        let mut clock = FixedStep::new(0.1, 10);
        assert_eq!(clock.advance(0.04), 0);
        assert_eq!(clock.advance(0.07), 1);
    }

    #[test]
    fn a_long_stall_is_capped_and_its_backlog_dropped() {
        let mut clock = FixedStep::new(0.1, 3);
        assert_eq!(clock.advance(5.0), 3);
        assert_eq!(clock.advance(0.0), 0);
    }

    #[test]
    fn negative_time_is_ignored() {
        let mut clock = FixedStep::new(0.1, 3);
        assert_eq!(clock.advance(-1.0), 0);
        assert_eq!(clock.advance(0.1), 1);
    }
}

use std::time::Instant;

use drape_core::time::FrameTimer;

/// Feeds monotonic wall-clock time into the shared [`FrameTimer`].
#[derive(Debug)]
pub struct FrameClock {
    origin: Instant,
    timer: FrameTimer,
}

impl FrameClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
            timer: FrameTimer::default(),
        }
    }

    /// Seconds since the previous call.
    pub fn tick(&mut self) -> f32 {
        self.timer.tick(self.origin.elapsed().as_secs_f64())
    }
}

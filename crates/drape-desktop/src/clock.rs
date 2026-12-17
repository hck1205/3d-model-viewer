use std::time::Instant;

/// Monotonic seconds since the app started, the time base the viewer expects.
#[derive(Debug)]
pub struct MonotonicClock {
    origin: Instant,
}

impl MonotonicClock {
    pub fn start() -> Self {
        Self { origin: Instant::now() }
    }

    pub fn now_seconds(&self) -> f64 {
        self.origin.elapsed().as_secs_f64()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_never_goes_backwards() {
        let clock = MonotonicClock::start();
        let first = clock.now_seconds();
        assert!(clock.now_seconds() >= first);
    }
}

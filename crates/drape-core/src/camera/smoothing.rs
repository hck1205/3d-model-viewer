/// Frame-rate independent exponential approach of `current` towards `goal`.
///
/// `sharpness` is the decay rate per second: higher values follow faster.
/// Using `exp` instead of a fixed lerp factor makes motion identical at
/// 30 Hz and 240 Hz.
pub fn approach(current: f32, goal: f32, sharpness: f32, dt_seconds: f32) -> f32 {
    let remaining = (-sharpness * dt_seconds).exp();
    goal + (current - goal) * remaining
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_dt_does_not_move() {
        assert_eq!(approach(1.0, 5.0, 10.0, 0.0), 1.0);
    }

    #[test]
    fn long_dt_converges_on_goal() {
        assert!((approach(1.0, 5.0, 10.0, 10.0) - 5.0).abs() < 1e-4);
    }

    #[test]
    fn two_half_steps_equal_one_full_step() {
        let half = approach(approach(0.0, 1.0, 8.0, 0.05), 1.0, 8.0, 0.05);
        let full = approach(0.0, 1.0, 8.0, 0.1);
        assert!((half - full).abs() < 1e-6);
    }
}

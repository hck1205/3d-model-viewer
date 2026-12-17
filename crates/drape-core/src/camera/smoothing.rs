use glam::Vec3;

/// Frame-rate independent exponential approach of `current` towards `goal`.
///
/// `sharpness` is the decay rate per second: higher values follow faster.
/// Using `exp` instead of a fixed lerp factor makes motion identical at
/// 30 Hz and 240 Hz.
pub fn approach(current: f32, goal: f32, sharpness: f32, dt_seconds: f32) -> f32 {
    goal + (current - goal) * remaining_fraction(sharpness, dt_seconds)
}

/// [`approach`] applied to every component of a vector.
pub fn approach_vec3(current: Vec3, goal: Vec3, sharpness: f32, dt_seconds: f32) -> Vec3 {
    goal + (current - goal) * remaining_fraction(sharpness, dt_seconds)
}

fn remaining_fraction(sharpness: f32, dt_seconds: f32) -> f32 {
    (-sharpness * dt_seconds).exp()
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
    fn vectors_approach_like_their_components() {
        let moved = approach_vec3(Vec3::ZERO, Vec3::new(2.0, 4.0, 8.0), 5.0, 0.1);
        assert!((moved.y - approach(0.0, 4.0, 5.0, 0.1)).abs() < 1e-6);
        assert!((moved.z - approach(0.0, 8.0, 5.0, 0.1)).abs() < 1e-6);
    }

    #[test]
    fn two_half_steps_equal_one_full_step() {
        let half = approach(approach(0.0, 1.0, 8.0, 0.05), 1.0, 8.0, 0.05);
        let full = approach(0.0, 1.0, 8.0, 0.1);
        assert!((half - full).abs() < 1e-6);
    }
}

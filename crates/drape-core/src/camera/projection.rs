use glam::Mat4;

/// Perspective projection with an infinite far plane and reversed depth.
///
/// Reverse-Z (near = 1, far = 0) distributes floating-point depth precision
/// evenly across the scene, eliminating z-fighting between garment layers
/// that sit millimetres apart (lining, shell, appliqués).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projection {
    pub vertical_fov_radians: f32,
    pub near: f32,
}

impl Projection {
    pub fn matrix(&self, aspect_ratio: f32) -> Mat4 {
        Mat4::perspective_infinite_reverse_rh(self.vertical_fov_radians, aspect_ratio, self.near)
    }
}

impl Default for Projection {
    /// A moderate telephoto field of view keeps garment proportions faithful,
    /// as in product photography.
    fn default() -> Self {
        Self {
            vertical_fov_radians: 30f32.to_radians(),
            near: 0.01,
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec4;

    use super::*;

    fn depth_at(distance: f32) -> f32 {
        let clip = Projection::default().matrix(1.0) * Vec4::new(0.0, 0.0, -distance, 1.0);
        clip.z / clip.w
    }

    #[test]
    fn near_plane_maps_to_depth_one() {
        assert!((depth_at(Projection::default().near) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn depth_decreases_towards_zero_with_distance() {
        assert!(depth_at(1.0) > depth_at(10.0));
        assert!(depth_at(1.0e6) < 1e-6);
    }
}

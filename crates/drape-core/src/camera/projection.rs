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

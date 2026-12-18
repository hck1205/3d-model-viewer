use glam::{Mat4, Vec3};

/// Matrices and position a renderer needs to draw one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraView {
    pub view: Mat4,
    pub projection: Mat4,
    pub eye: Vec3,
}

impl CameraView {
    pub fn view_projection(&self) -> Mat4 {
        self.projection * self.view
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_projection_applies_view_first() {
        let camera = CameraView {
            view: Mat4::from_translation(Vec3::X),
            projection: Mat4::from_scale(Vec3::splat(2.0)),
            eye: Vec3::ZERO,
        };
        assert_eq!(
            camera.view_projection().transform_point3(Vec3::ZERO),
            Vec3::new(2.0, 0.0, 0.0)
        );
    }
}

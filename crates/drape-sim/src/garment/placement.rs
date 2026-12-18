use glam::{Quat, Vec2, Vec3};

/// Where a pattern piece hangs before sewing. Pattern +Y is always up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
    /// In a vertical plane: the pattern origin moves to `origin` and the
    /// piece turns `yaw` radians about the vertical. With zero yaw it faces
    /// +Z (towards the viewer), pattern +X to the right.
    Flat { origin: Vec3, yaw: f32 },
    /// Curved around a vertical cylinder of `radius` through `axis`: pattern
    /// +X runs along the circumference, with the pattern origin at angle
    /// `yaw` (zero faces +Z). Pieces wrapped around the body start close to
    /// their final shape, so seams are short and close without buckling.
    Wrapped { axis: Vec3, radius: f32, yaw: f32 },
}

impl Placement {
    /// Flat, facing forward, in front of the body.
    pub fn front(origin: Vec3) -> Self {
        Self::Flat { origin, yaw: 0.0 }
    }

    /// Flat, facing backward, behind the body: pattern +X points to world −X.
    pub fn back(origin: Vec3) -> Self {
        Self::Flat {
            origin,
            yaw: std::f32::consts::PI,
        }
    }

    pub fn place(&self, point: Vec2) -> Vec3 {
        match *self {
            Self::Flat { origin, yaw } => origin + Quat::from_rotation_y(yaw) * point.extend(0.0),
            Self::Wrapped { axis, radius, yaw } => {
                let angle = yaw + point.x / radius;
                axis + Vec3::new(radius * angle.sin(), point.y, radius * angle.cos())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI};

    use super::*;

    #[test]
    fn front_placement_only_translates() {
        let placement = Placement::front(Vec3::new(0.0, 1.0, 0.2));
        assert_eq!(placement.place(Vec2::new(0.3, 0.1)), Vec3::new(0.3, 1.1, 0.2));
    }

    #[test]
    fn back_placement_mirrors_left_and_right() {
        let placement = Placement::back(Vec3::new(0.0, 1.0, -0.2));
        assert!(
            placement
                .place(Vec2::new(0.3, 0.1))
                .abs_diff_eq(Vec3::new(-0.3, 1.1, -0.2), 1e-6)
        );
    }

    #[test]
    fn wrapped_placement_keeps_every_point_on_the_cylinder() {
        let placement = Placement::Wrapped {
            axis: Vec3::new(0.0, 1.0, 0.0),
            radius: 0.25,
            yaw: 0.0,
        };
        for x in [-0.3, 0.0, 0.2] {
            let placed = placement.place(Vec2::new(x, 0.5));
            assert!((placed.x.hypot(placed.z) - 0.25).abs() < 1e-6);
            assert!((placed.y - 1.5).abs() < 1e-6);
        }
    }

    #[test]
    fn wrapped_placement_follows_the_circumference() {
        let radius = 0.25;
        let placement = Placement::Wrapped {
            axis: Vec3::ZERO,
            radius,
            yaw: 0.0,
        };
        // A quarter of the circumference to the right ends at +X.
        let quarter = placement.place(Vec2::new(radius * FRAC_PI_2, 0.0));
        assert!(quarter.abs_diff_eq(Vec3::new(radius, 0.0, 0.0), 1e-6));
    }

    #[test]
    fn wrapped_back_mirrors_like_flat_back() {
        let placement = Placement::Wrapped {
            axis: Vec3::ZERO,
            radius: 0.25,
            yaw: PI,
        };
        assert!(placement.place(Vec2::new(0.1, 0.0)).x < 0.0);
        assert!(placement.place(Vec2::ZERO).z < 0.0);
    }
}

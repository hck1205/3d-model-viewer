use glam::{Mat4, Vec3};

/// Axis-aligned bounding box.
///
/// An *empty* box has `min > max` so that including the first point
/// initialises it without a special case.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub const EMPTY: Self = Self {
        min: Vec3::splat(f32::INFINITY),
        max: Vec3::splat(f32::NEG_INFINITY),
    };

    pub fn from_points(points: impl IntoIterator<Item = Vec3>) -> Self {
        points.into_iter().fold(Self::EMPTY, Self::including)
    }

    pub fn is_empty(&self) -> bool {
        self.min.cmpgt(self.max).any()
    }

    #[must_use]
    pub fn including(self, point: Vec3) -> Self {
        Self {
            min: self.min.min(point),
            max: self.max.max(point),
        }
    }

    #[must_use]
    pub fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    /// Radius of the sphere that encloses the box.
    pub fn bounding_radius(&self) -> f32 {
        (self.max - self.min).length() * 0.5
    }

    /// Bounds of this box after `transform`, computed from its eight corners.
    #[must_use]
    pub fn transformed(&self, transform: &Mat4) -> Self {
        if self.is_empty() {
            return *self;
        }
        Self::from_points(self.corners().map(|corner| transform.transform_point3(corner)))
    }

    fn corners(&self) -> [Vec3; 8] {
        let (lo, hi) = (self.min, self.max);
        [
            Vec3::new(lo.x, lo.y, lo.z),
            Vec3::new(hi.x, lo.y, lo.z),
            Vec3::new(lo.x, hi.y, lo.z),
            Vec3::new(hi.x, hi.y, lo.z),
            Vec3::new(lo.x, lo.y, hi.z),
            Vec3::new(hi.x, lo.y, hi.z),
            Vec3::new(lo.x, hi.y, hi.z),
            Vec3::new(hi.x, hi.y, hi.z),
        ]
    }
}

impl Default for Aabb {
    fn default() -> Self {
        Self::EMPTY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_box_reports_empty() {
        assert!(Aabb::EMPTY.is_empty());
    }

    #[test]
    fn a_single_point_is_not_empty() {
        assert!(!Aabb::EMPTY.including(Vec3::ONE).is_empty());
    }

    #[test]
    fn center_and_radius_describe_the_enclosing_sphere() {
        let aabb = Aabb::from_points([Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0)]);
        assert_eq!(aabb.center(), Vec3::ZERO);
        assert!((aabb.bounding_radius() - 3f32.sqrt()).abs() < 1e-6);
    }

    #[test]
    fn transforming_an_empty_box_keeps_it_empty() {
        assert!(Aabb::EMPTY.transformed(&Mat4::from_scale(Vec3::splat(2.0))).is_empty());
    }

    #[test]
    fn rotation_grows_the_box_to_fit_all_corners() {
        let aabb = Aabb::from_points([Vec3::new(-1.0, -0.1, -1.0), Vec3::new(1.0, 0.1, 1.0)]);
        let rotated = aabb.transformed(&Mat4::from_rotation_y(std::f32::consts::FRAC_PI_4));
        assert!((rotated.max.x - 2f32.sqrt()).abs() < 1e-5);
    }

    #[test]
    fn from_points_spans_all_points() {
        let aabb = Aabb::from_points([Vec3::new(-1.0, 2.0, 0.0), Vec3::new(3.0, -4.0, 5.0)]);
        assert_eq!(aabb.min, Vec3::new(-1.0, -4.0, 0.0));
        assert_eq!(aabb.max, Vec3::new(3.0, 2.0, 5.0));
    }

    #[test]
    fn union_with_empty_is_identity() {
        let aabb = Aabb::from_points([Vec3::ZERO, Vec3::ONE]);
        assert_eq!(aabb.union(Aabb::EMPTY), aabb);
    }

    #[test]
    fn translation_moves_the_box() {
        let aabb = Aabb::from_points([Vec3::ZERO, Vec3::ONE]);
        let moved = aabb.transformed(&Mat4::from_translation(Vec3::X * 10.0));
        assert_eq!(moved.min, Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(moved.max, Vec3::new(11.0, 1.0, 1.0));
    }
}

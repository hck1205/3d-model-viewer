use glam::Vec3A;

/// A convex shape the cloth cannot pass through.
///
/// Analytic shapes make the distance query exact and branch-light, which is
/// what the solver needs: it runs for every particle in every substep.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Collider {
    Sphere {
        center: Vec3A,
        radius: f32,
    },
    /// A segment from `start` to `end`, inflated by `radius`: limbs, torso.
    Capsule {
        start: Vec3A,
        end: Vec3A,
        radius: f32,
    },
    /// Everything below the plane `dot(normal, p) = offset` is solid.
    Plane {
        normal: Vec3A,
        offset: f32,
    },
}

/// The closest point on a collider's surface, seen from a query point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfacePoint {
    /// Signed: negative inside the collider.
    pub distance: f32,
    /// Outward unit normal at the closest surface point.
    pub normal: Vec3A,
}

impl Collider {
    /// The ground plane at y = 0.
    pub fn floor() -> Self {
        Self::Plane {
            normal: Vec3A::Y,
            offset: 0.0,
        }
    }

    /// The surface point when `point` is closer than `margin` to the surface
    /// (or inside), `None` otherwise. Cheaper than [`closest_surface`]
    /// for the common case of a clear point: no square root is taken.
    ///
    /// [`closest_surface`]: Self::closest_surface
    pub fn surface_within(&self, point: Vec3A, margin: f32) -> Option<SurfacePoint> {
        match *self {
            Self::Sphere { center, radius } => {
                near_point(point, center, radius + margin).then(|| around_point(point, center, radius))
            }
            Self::Capsule { start, end, radius } => {
                let core = closest_on_segment(point, start, end);
                near_point(point, core, radius + margin).then(|| around_point(point, core, radius))
            }
            Self::Plane { .. } => Some(self.closest_surface(point)).filter(|surface| surface.distance < margin),
        }
    }

    pub fn closest_surface(&self, point: Vec3A) -> SurfacePoint {
        match *self {
            Self::Sphere { center, radius } => around_point(point, center, radius),
            Self::Capsule { start, end, radius } => around_point(point, closest_on_segment(point, start, end), radius),
            Self::Plane { normal, offset } => SurfacePoint {
                distance: normal.dot(point) - offset,
                normal,
            },
        }
    }
}

fn near_point(point: Vec3A, core: Vec3A, reach: f32) -> bool {
    point.distance_squared(core) < reach * reach
}

/// Surface of a ball of `radius` around `core`.
fn around_point(point: Vec3A, core: Vec3A, radius: f32) -> SurfacePoint {
    let offset = point - core;
    let length = offset.length();
    SurfacePoint {
        distance: length - radius,
        // At the exact core every direction is equally close; pick "up".
        normal: if length > f32::EPSILON {
            offset / length
        } else {
            Vec3A::Y
        },
    }
}

fn closest_on_segment(point: Vec3A, start: Vec3A, end: Vec3A) -> Vec3A {
    let axis = end - start;
    let length_squared = axis.length_squared();
    if length_squared <= f32::EPSILON {
        return start;
    }
    let t = ((point - start).dot(axis) / length_squared).clamp(0.0, 1.0);
    start + axis * t
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAPSULE: Collider = Collider::Capsule {
        start: Vec3A::ZERO,
        end: Vec3A::new(0.0, 2.0, 0.0),
        radius: 0.5,
    };

    #[test]
    fn sphere_distance_is_signed() {
        let sphere = Collider::Sphere {
            center: Vec3A::ZERO,
            radius: 1.0,
        };
        assert_eq!(sphere.closest_surface(Vec3A::new(3.0, 0.0, 0.0)).distance, 2.0);
        assert_eq!(sphere.closest_surface(Vec3A::new(0.25, 0.0, 0.0)).distance, -0.75);
    }

    #[test]
    fn capsule_side_points_straight_out() {
        let surface = CAPSULE.closest_surface(Vec3A::new(2.0, 1.0, 0.0));
        assert_eq!(surface.distance, 1.5);
        assert_eq!(surface.normal, Vec3A::X);
    }

    #[test]
    fn capsule_ends_are_rounded() {
        let surface = CAPSULE.closest_surface(Vec3A::new(0.0, 3.0, 0.0));
        assert_eq!(surface.distance, 0.5);
        assert_eq!(surface.normal, Vec3A::Y);
    }

    #[test]
    fn degenerate_capsule_behaves_like_a_sphere() {
        let capsule = Collider::Capsule {
            start: Vec3A::ONE,
            end: Vec3A::ONE,
            radius: 1.0,
        };
        assert_eq!(capsule.closest_surface(Vec3A::new(1.0, 1.0, 4.0)).distance, 2.0);
    }

    #[test]
    fn plane_distance_is_height_above_it() {
        let surface = Collider::floor().closest_surface(Vec3A::new(5.0, -0.25, 7.0));
        assert_eq!(surface.distance, -0.25);
        assert_eq!(surface.normal, Vec3A::Y);
    }

    #[test]
    fn surface_within_agrees_with_closest_surface_near_the_collider() {
        for collider in [
            CAPSULE,
            Collider::floor(),
            Collider::Sphere {
                center: Vec3A::ONE,
                radius: 0.3,
            },
        ] {
            for point in [
                Vec3A::new(0.2, 0.1, 0.0),
                Vec3A::new(0.9, 1.1, 1.0),
                Vec3A::new(0.0, 2.6, 0.0),
            ] {
                let exact = collider.closest_surface(point);
                let within = collider.surface_within(point, 0.1);
                assert_eq!(
                    within,
                    (exact.distance < 0.1).then_some(exact),
                    "{collider:?} at {point:?}"
                );
            }
        }
    }

    #[test]
    fn query_at_the_core_still_yields_a_unit_normal() {
        let sphere = Collider::Sphere {
            center: Vec3A::ZERO,
            radius: 1.0,
        };
        let surface = sphere.closest_surface(Vec3A::ZERO);
        assert!(surface.normal.is_normalized());
    }
}

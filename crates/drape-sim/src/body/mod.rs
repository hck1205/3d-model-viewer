//! What the cloth rests on: a body built from simple convex shapes.

mod collider;
mod mannequin;
mod tessellation;

use glam::Vec3A;

pub use collider::{Collider, SurfacePoint};
pub use mannequin::mannequin;
pub use tessellation::{SurfaceMesh, tessellate};

/// A union of colliders, e.g. a mannequin standing on the floor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Body {
    pub colliders: Vec<Collider>,
}

/// How far, and in which direction, a particle was pushed out of a body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    pub normal: Vec3A,
    pub depth: f32,
}

impl Body {
    pub fn new(colliders: Vec<Collider>) -> Self {
        Self { colliders }
    }

    /// Just the ground plane at y = 0.
    pub fn floor_only() -> Self {
        Self::new(vec![Collider::floor()])
    }

    /// Moves `point` until it is at least `thickness` outside every collider.
    /// Returns the deepest correction, or `None` if the point was clear.
    pub fn push_out(&self, point: &mut Vec3A, thickness: f32) -> Option<Contact> {
        let mut deepest: Option<Contact> = None;
        for collider in &self.colliders {
            if let Some(surface) = collider.surface_within(*point, thickness) {
                let depth = thickness - surface.distance;
                *point += surface.normal * depth;
                if deepest.is_none_or(|contact| depth > contact.depth) {
                    deepest = Some(Contact {
                        normal: surface.normal,
                        depth,
                    });
                }
            }
        }
        deepest
    }

    /// Render meshes for every finite collider (the floor is left out).
    pub fn surface_meshes(&self, detail: u32) -> Vec<SurfaceMesh> {
        self.colliders
            .iter()
            .filter_map(|collider| tessellate(collider, detail))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_point_is_left_alone() {
        let mut point = Vec3A::new(0.0, 1.0, 0.0);
        assert_eq!(Body::floor_only().push_out(&mut point, 0.01), None);
        assert_eq!(point, Vec3A::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn point_below_the_floor_is_lifted_to_the_thickness() {
        let mut point = Vec3A::new(0.3, -0.5, 0.2);
        let contact = Body::floor_only().push_out(&mut point, 0.01).unwrap();
        assert!((point.y - 0.01).abs() < 1e-6);
        assert_eq!(contact.normal, Vec3A::Y);
        assert!((contact.depth - 0.51).abs() < 1e-6);
    }

    #[test]
    fn deepest_contact_is_reported() {
        let body = Body::new(vec![
            Collider::floor(),
            Collider::Sphere {
                center: Vec3A::new(0.0, -0.5, 0.0),
                radius: 1.0,
            },
        ]);
        let mut point = Vec3A::new(0.0, 0.0, 0.0);
        let contact = body.push_out(&mut point, 0.0).unwrap();
        assert!((contact.depth - 0.5).abs() < 1e-6, "{contact:?}");
        assert!((point.y - 0.5).abs() < 1e-6);
    }

    #[test]
    fn floor_has_no_render_mesh() {
        assert!(Body::floor_only().surface_meshes(8).is_empty());
    }
}

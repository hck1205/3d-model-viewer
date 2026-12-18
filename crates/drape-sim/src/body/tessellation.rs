use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};

use super::Collider;

/// A triangle mesh for drawing a collider.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SurfaceMesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<u32>,
}

/// Triangulates a finite collider; planes are unbounded and yield `None`.
/// `detail` is the number of segments around the circumference.
pub fn tessellate(collider: &Collider, detail: u32) -> Option<SurfaceMesh> {
    match *collider {
        Collider::Sphere { center, radius } => Some(capsule_mesh(center.into(), center.into(), radius, detail)),
        Collider::Capsule { start, end, radius } => Some(capsule_mesh(start.into(), end.into(), radius, detail)),
        Collider::Plane { .. } => None,
    }
}

/// A capsule is a UV sphere split at its equator, with the two halves pulled
/// apart along the axis. A sphere is the zero-length case.
fn capsule_mesh(start: Vec3, end: Vec3, radius: f32, detail: u32) -> SurfaceMesh {
    let segments = detail.max(3);
    let rings_per_cap = (segments / 4).max(1);
    let axis = end - start;
    let orientation = Quat::from_rotation_arc(Vec3::Y, axis.try_normalize().unwrap_or(Vec3::Y));

    let mut mesh = SurfaceMesh::default();
    // Bottom cap from the south pole to the equator, then the top cap from the
    // equator to the north pole; the duplicated equator forms the cylinder.
    let caps = [(-FRAC_PI_2, 0.0), (0.0, axis.length())];
    for (first_latitude, axis_offset) in caps {
        for ring in 0..=rings_per_cap {
            let latitude = first_latitude + ring as f32 / rings_per_cap as f32 * FRAC_PI_2;
            for segment in 0..=segments {
                let longitude = segment as f32 / segments as f32 * TAU;
                let direction = Vec3::new(
                    latitude.cos() * longitude.cos(),
                    latitude.sin(),
                    latitude.cos() * longitude.sin(),
                );
                let normal = orientation * direction;
                mesh.normals.push(normal);
                mesh.positions
                    .push(start + orientation * Vec3::Y * axis_offset + normal * radius);
            }
        }
    }

    let columns = segments + 1;
    let rings = 2 * (rings_per_cap + 1);
    for ring in 0..rings - 1 {
        for segment in 0..segments {
            let a = ring * columns + segment;
            let (above, next, above_next) = (a + columns, a + 1, a + columns + 1);
            mesh.indices
                .extend_from_slice(&[a, above, next, next, above, above_next]);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use glam::Vec3A;

    use super::*;

    fn capsule() -> Collider {
        Collider::Capsule {
            start: Vec3A::new(1.0, 0.0, 0.0),
            end: Vec3A::new(1.0, 0.0, 2.0),
            radius: 0.5,
        }
    }

    #[test]
    fn every_vertex_lies_on_the_collider_surface() {
        let collider = capsule();
        let mesh = tessellate(&collider, 16).unwrap();
        for position in &mesh.positions {
            let distance = collider.closest_surface(Vec3A::from(*position)).distance;
            assert!(distance.abs() < 1e-5, "{position:?} is {distance} off the surface");
        }
    }

    #[test]
    fn triangles_wind_outwards() {
        let collider = capsule();
        let mesh = tessellate(&collider, 12).unwrap();
        let (triangles, _) = mesh.indices.as_chunks::<3>();
        for triangle in triangles {
            let [a, b, c] = triangle.map(|i| mesh.positions[i as usize]);
            let face_normal = (b - a).cross(c - a);
            if face_normal.length_squared() < 1e-12 {
                continue; // Collapsed triangles at the poles.
            }
            let outward = collider.closest_surface(Vec3A::from((a + b + c) / 3.0)).normal;
            assert!(face_normal.dot(outward.into()) > 0.0);
        }
    }

    #[test]
    fn normals_are_unit_length() {
        let sphere = Collider::Sphere {
            center: Vec3A::ZERO,
            radius: 2.0,
        };
        let mesh = tessellate(&sphere, 8).unwrap();
        assert!(mesh.normals.iter().all(|n| n.is_normalized()));
        assert_eq!(mesh.normals.len(), mesh.positions.len());
    }

    #[test]
    fn planes_cannot_be_tessellated() {
        assert_eq!(tessellate(&Collider::floor(), 8), None);
    }
}

use glam::{Vec2, Vec3};

use super::ClothMesh;

/// A flat rectangular piece of fabric, optionally with a round hole in the
/// middle (a poncho's neck opening).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    /// Extent along X, in metres.
    pub width: f32,
    /// Extent along Z, in metres.
    pub depth: f32,
    /// Quads along each side. Particle count grows with its square.
    pub segments: u32,
    /// Radius of the central hole; zero for none.
    pub hole_radius: f32,
}

impl Sheet {
    pub fn square(size: f32, segments: u32) -> Self {
        Self {
            width: size,
            depth: size,
            segments,
            hole_radius: 0.0,
        }
    }

    #[must_use]
    pub fn with_hole(self, radius: f32) -> Self {
        Self {
            hole_radius: radius,
            ..self
        }
    }

    /// Lays the sheet out horizontally (in the XZ plane), centred on `center`,
    /// with its front face pointing up.
    pub fn build(&self, center: Vec3) -> ClothMesh {
        let segments = self.segments.max(1);
        let columns = segments + 1;
        let size = Vec2::new(self.width, self.depth);

        let grid = (0..columns).flat_map(|row| (0..columns).map(move |column| Vec2::new(column as f32, row as f32)));
        let uvs: Vec<Vec2> = grid.map(|cell| cell / segments as f32).collect();
        let positions = uvs
            .iter()
            .map(|uv| {
                let planar = (*uv - 0.5) * size;
                center + Vec3::new(planar.x, 0.0, planar.y)
            })
            .collect();

        let mut mesh = ClothMesh::at_rest(positions, uvs, grid_indices(segments));
        if self.hole_radius > 0.0 {
            cut_hole(&mut mesh, center, self.hole_radius);
        }
        mesh
    }
}

/// Two triangles per quad, with the diagonal alternating in a checkerboard
/// so that the fabric has no preferred shear direction.
fn grid_indices(segments: u32) -> Vec<u32> {
    let columns = segments + 1;
    let mut indices = Vec::with_capacity((segments * segments * 6) as usize);
    for row in 0..segments {
        for column in 0..segments {
            let a = row * columns + column;
            let (b, c, d) = (a + 1, a + columns, a + columns + 1);
            let quad = if (row + column).is_multiple_of(2) {
                [a, c, b, b, c, d]
            } else {
                [a, c, d, a, d, b]
            };
            indices.extend_from_slice(&quad);
        }
    }
    indices
}

fn cut_hole(mesh: &mut ClothMesh, center: Vec3, radius: f32) {
    let positions = &mesh.positions;
    let is_outside_hole = |triangle: &[u32; 3]| {
        let centroid = triangle.iter().map(|&i| positions[i as usize]).sum::<Vec3>() / 3.0;
        (centroid - center).length_squared() > radius * radius
    };
    let (triangles, _) = mesh.indices.as_chunks::<3>();
    mesh.indices = triangles
        .iter()
        .filter(|triangle| is_outside_hole(triangle))
        .flatten()
        .copied()
        .collect();
    mesh.remove_unreferenced_vertices();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face_normal(mesh: &ClothMesh, triangle: [usize; 3]) -> Vec3 {
        let [a, b, c] = triangle.map(|i| mesh.positions[i]);
        (b - a).cross(c - a)
    }

    #[test]
    fn grid_has_expected_vertex_and_triangle_counts() {
        let mesh = Sheet::square(1.0, 4).build(Vec3::ZERO);
        assert_eq!(mesh.vertex_count(), 25);
        assert_eq!(mesh.triangles().count(), 32);
    }

    #[test]
    fn sheet_is_centred_and_spans_its_size() {
        let mesh = Sheet {
            width: 2.0,
            depth: 1.0,
            segments: 3,
            hole_radius: 0.0,
        }
        .build(Vec3::Y);
        let (min, max) = mesh
            .positions
            .iter()
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), &p| {
                (lo.min(p), hi.max(p))
            });
        assert_eq!(min, Vec3::new(-1.0, 1.0, -0.5));
        assert_eq!(max, Vec3::new(1.0, 1.0, 0.5));
    }

    #[test]
    fn every_triangle_faces_up() {
        let mesh = Sheet::square(1.0, 5).build(Vec3::ZERO);
        assert!(mesh.triangles().all(|triangle| face_normal(&mesh, triangle).y > 0.0));
    }

    #[test]
    fn uvs_cover_the_unit_square() {
        let mesh = Sheet::square(3.0, 2).build(Vec3::ZERO);
        assert_eq!(mesh.uvs.first(), Some(&Vec2::ZERO));
        assert_eq!(mesh.uvs.last(), Some(&Vec2::ONE));
    }

    #[test]
    fn hole_removes_the_middle_of_the_sheet() {
        let mesh = Sheet::square(1.0, 10).with_hole(0.2).build(Vec3::ZERO);
        let full = Sheet::square(1.0, 10).build(Vec3::ZERO);

        assert!(mesh.triangles().count() < full.triangles().count());
        assert!(mesh.positions.iter().all(|p| p.length() > 0.1));
        assert!(mesh.indices.iter().all(|&i| (i as usize) < mesh.vertex_count()));
    }

    #[test]
    fn zero_segments_still_builds_one_quad() {
        assert_eq!(Sheet::square(1.0, 0).build(Vec3::ZERO).triangles().count(), 2);
    }
}

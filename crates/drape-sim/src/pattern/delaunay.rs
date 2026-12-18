use glam::{DVec2, Vec2};

/// Delaunay triangulation (Bowyer–Watson) of `points`, counter-clockwise.
///
/// Runs once per pattern at load time, so the simple quadratic algorithm is
/// fast enough (a few milliseconds for thousands of points). Predicates use
/// f64: f32 circumcircle tests misjudge the near-degenerate cases that
/// regular lattices are full of.
pub fn triangulate(points: &[Vec2]) -> Vec<[u32; 3]> {
    if points.len() < 3 {
        return Vec::new();
    }
    let mut vertices: Vec<DVec2> = points.iter().map(|p| p.as_dvec2()).collect();
    let first_super = vertices.len() as u32;
    vertices.extend(super_triangle(&vertices));

    let mut triangles = vec![Triangle::new(
        [first_super, first_super + 1, first_super + 2],
        &vertices,
    )];
    let mut boundary: Vec<[u32; 2]> = Vec::new();
    for index in 0..first_super {
        insert(index, &vertices, &mut triangles, &mut boundary);
    }

    triangles
        .into_iter()
        .map(|triangle| triangle.corners)
        .filter(|corners| corners.iter().all(|&corner| corner < first_super))
        .collect()
}

#[derive(Debug, Clone, Copy)]
struct Triangle {
    corners: [u32; 3],
    circumcenter: DVec2,
    radius_squared: f64,
}

impl Triangle {
    /// `corners` must be counter-clockwise.
    fn new(corners: [u32; 3], vertices: &[DVec2]) -> Self {
        let [a, b, c] = corners.map(|corner| vertices[corner as usize]);
        let (ab, ac) = (b - a, c - a);
        let denominator = 2.0 * ab.perp_dot(ac);
        let offset = DVec2::new(
            ac.y * ab.length_squared() - ab.y * ac.length_squared(),
            ab.x * ac.length_squared() - ac.x * ab.length_squared(),
        ) / denominator;
        Self {
            corners,
            circumcenter: a + offset,
            radius_squared: offset.length_squared(),
        }
    }

    fn circumcircle_contains(&self, point: DVec2) -> bool {
        point.distance_squared(self.circumcenter) < self.radius_squared * (1.0 - 1e-12)
    }
}

/// A triangle comfortably enclosing every point.
fn super_triangle(points: &[DVec2]) -> [DVec2; 3] {
    let min = points.iter().copied().fold(DVec2::INFINITY, DVec2::min);
    let max = points.iter().copied().fold(DVec2::NEG_INFINITY, DVec2::max);
    let center = (min + max) * 0.5;
    let size = (max - min).max_element().max(1e-9) * 20.0;
    [
        center + DVec2::new(-size, -size),
        center + DVec2::new(size, -size),
        center + DVec2::new(0.0, size),
    ]
}

/// Removes every triangle whose circumcircle holds the new point and fills
/// the hole with a fan around it.
fn insert(index: u32, vertices: &[DVec2], triangles: &mut Vec<Triangle>, boundary: &mut Vec<[u32; 2]>) {
    let point = vertices[index as usize];
    boundary.clear();
    triangles.retain(|triangle| {
        if !triangle.circumcircle_contains(point) {
            return true;
        }
        let [a, b, c] = triangle.corners;
        for edge in [[a, b], [b, c], [c, a]] {
            // An edge shared by two removed triangles is inside the hole.
            if let Some(shared) = boundary.iter().position(|&other| other == [edge[1], edge[0]]) {
                boundary.swap_remove(shared);
            } else {
                boundary.push(edge);
            }
        }
        false
    });
    triangles.extend(boundary.iter().map(|&[a, b]| Triangle::new([a, b, index], vertices)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signed_area(points: &[Vec2], [a, b, c]: [u32; 3]) -> f32 {
        let [a, b, c] = [a, b, c].map(|i| points[i as usize]);
        (b - a).perp_dot(c - a) * 0.5
    }

    fn grid(columns: u32, rows: u32) -> Vec<Vec2> {
        (0..rows)
            .flat_map(|y| (0..columns).map(move |x| Vec2::new(x as f32, y as f32)))
            .collect()
    }

    #[test]
    fn square_becomes_two_triangles() {
        let points = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
        assert_eq!(triangulate(&points).len(), 2);
    }

    #[test]
    fn triangles_are_counter_clockwise_and_cover_the_hull() {
        let points = grid(6, 5);
        let triangles = triangulate(&points);
        assert!(triangles.iter().all(|&t| signed_area(&points, t) > 0.0));
        let covered: f32 = triangles.iter().map(|&t| signed_area(&points, t)).sum();
        assert!((covered - 20.0).abs() < 1e-4, "covered {covered}");
    }

    #[test]
    fn no_point_lies_inside_any_circumcircle() {
        let points: Vec<Vec2> = (0..40)
            .map(|i| {
                let angle = i as f32 * 2.399_963; // golden angle: an irregular spread
                Vec2::new(angle.cos(), angle.sin()) * (i as f32).sqrt()
            })
            .collect();
        let vertices: Vec<DVec2> = points.iter().map(|p| p.as_dvec2()).collect();
        for corners in triangulate(&points) {
            let triangle = Triangle::new(corners, &vertices);
            for (index, point) in vertices.iter().enumerate() {
                if !corners.contains(&(index as u32)) {
                    assert!(!triangle.circumcircle_contains(*point));
                }
            }
        }
    }

    #[test]
    fn too_few_points_yield_nothing() {
        assert!(triangulate(&[Vec2::ZERO, Vec2::X]).is_empty());
    }
}

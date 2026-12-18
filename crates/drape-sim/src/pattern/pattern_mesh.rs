use glam::Vec2;

use super::{Pattern, delaunay};

/// A pattern piece filled with near-equilateral triangles.
#[derive(Debug, Clone, PartialEq)]
pub struct PatternMesh {
    /// Vertex positions in pattern space (metres).
    pub points: Vec<Vec2>,
    /// Counter-clockwise triangle list.
    pub indices: Vec<u32>,
    /// For every outline edge, its vertices in order from start to end
    /// corner (both included). Seams stitch these chains together.
    pub edge_vertices: Vec<Vec<u32>>,
}

/// Triangulates `pattern` with triangles about `spacing` metres across.
///
/// `edge_segments[i]` fixes how many segments edge `i` is split into, so
/// that two edges sewn together get the same number of vertices.
pub fn mesh_pattern(pattern: &Pattern, spacing: f32, edge_segments: &[u32]) -> PatternMesh {
    debug_assert_eq!(edge_segments.len(), pattern.edge_count());
    let (mut points, edge_vertices) = outline_points(pattern, edge_segments);
    points.extend(interior_points(pattern, spacing));

    let mut triangles: Vec<[u32; 3]> = delaunay::triangulate(&points)
        .into_iter()
        .filter(|triangle| pattern.contains(centroid(&points, triangle)))
        .collect();
    sort_into_rows(&mut triangles, &points, spacing);
    let indices = triangles.into_iter().flatten().collect();
    PatternMesh {
        points,
        indices,
        edge_vertices,
    }
}

/// How many segments an edge of `length` needs to stay within `spacing`.
/// A ratio a hair above a whole number (float noise, e.g. 0.3 / 0.03)
/// does not earn an extra segment.
pub fn segments_for(length: f32, spacing: f32) -> u32 {
    const TOLERANCE: f32 = 1e-4;
    ((length / spacing - TOLERANCE).ceil() as u32).max(1)
}

fn outline_points(pattern: &Pattern, edge_segments: &[u32]) -> (Vec<Vec2>, Vec<Vec<u32>>) {
    let mut points = Vec::new();
    let mut chains: Vec<Vec<u32>> = Vec::with_capacity(pattern.edge_count());
    for (edge, &segments) in edge_segments.iter().enumerate() {
        let (start, end) = pattern.edge(edge);
        let first = points.len() as u32;
        // The end corner is the next edge's first point, added by that edge.
        points.extend((0..segments).map(|step| start.lerp(end, step as f32 / segments as f32)));
        chains.push((first..first + segments).collect());
    }
    for edge in 0..chains.len() {
        let next_corner = chains[(edge + 1) % chains.len()][0];
        chains[edge].push(next_corner);
    }
    (points, chains)
}

/// A triangular lattice clear of the outline by more than half a spacing,
/// which keeps every outline segment an edge of the Delaunay triangulation.
fn interior_points(pattern: &Pattern, spacing: f32) -> impl Iterator<Item = Vec2> + '_ {
    let (min, max) = pattern.bounds();
    let row_height = spacing * 3f32.sqrt() * 0.5;
    let rows = ((max.y - min.y) / row_height) as u32 + 1;
    let columns = ((max.x - min.x) / spacing) as u32 + 2;
    (0..rows)
        .flat_map(move |row| {
            let shift = if row % 2 == 1 { spacing * 0.5 } else { 0.0 };
            (0..columns).map(move |column| min + Vec2::new(column as f32 * spacing + shift, row as f32 * row_height))
        })
        .filter(move |&point| pattern.contains(point) && pattern.distance_to_outline(point) > spacing * 0.6)
}

/// Orders triangles in rows, bottom to top and left to right within a row.
///
/// The solver makes a single Gauss–Seidel pass over the edges per substep,
/// in the order the triangles list them. Delaunay output is scattered over
/// the piece, and in that order corrections barely propagate: the leftover
/// error turns into velocity and crumpled cloth never stops crawling.
/// Neighbouring edges in sequence, as in a grid, settle it.
fn sort_into_rows(triangles: &mut [[u32; 3]], points: &[Vec2], spacing: f32) {
    let row_and_x = |triangle: &[u32; 3]| {
        let center = centroid(points, triangle);
        ((center.y / spacing).floor() as i32, center.x)
    };
    triangles.sort_by(|a, b| {
        let ((row_a, x_a), (row_b, x_b)) = (row_and_x(a), row_and_x(b));
        row_a.cmp(&row_b).then(x_a.total_cmp(&x_b))
    });
}

fn centroid(points: &[Vec2], triangle: &[u32; 3]) -> Vec2 {
    triangle.iter().map(|&index| points[index as usize]).sum::<Vec2>() / 3.0
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn rectangle(width: f32, height: f32) -> Pattern {
        Pattern::new(
            "rect",
            vec![
                Vec2::ZERO,
                Vec2::new(width, 0.0),
                Vec2::new(width, height),
                Vec2::new(0.0, height),
            ],
        )
    }

    fn l_shape() -> Pattern {
        let corners = [(0.0, 0.0), (0.4, 0.0), (0.4, 0.2), (0.2, 0.2), (0.2, 0.4), (0.0, 0.4)];
        Pattern::new("L", corners.map(|(x, y)| Vec2::new(x, y)).to_vec())
    }

    fn mesh(pattern: &Pattern, spacing: f32) -> PatternMesh {
        let segments: Vec<u32> = (0..pattern.edge_count())
            .map(|edge| segments_for(pattern.edge_length(edge), spacing))
            .collect();
        mesh_pattern(pattern, spacing, &segments)
    }

    fn triangles(mesh: &PatternMesh) -> &[[u32; 3]] {
        mesh.indices.as_chunks::<3>().0
    }

    fn triangle_area(mesh: &PatternMesh, triangle: &[u32; 3]) -> f32 {
        let [a, b, c] = triangle.map(|index| mesh.points[index as usize]);
        (b - a).perp_dot(c - a) * 0.5
    }

    fn edges(mesh: &PatternMesh) -> HashSet<[u32; 2]> {
        triangles(mesh)
            .iter()
            .flat_map(|t| [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]])
            .map(|[a, b]| if a < b { [a, b] } else { [b, a] })
            .collect()
    }

    #[test]
    fn triangles_cover_exactly_the_pattern_area() {
        for pattern in [rectangle(0.5, 0.3), l_shape()] {
            let mesh = mesh(&pattern, 0.03);
            let covered: f32 = triangles(&mesh).iter().map(|t| triangle_area(&mesh, t)).sum();
            assert!(
                (covered - pattern.area()).abs() < 1e-4,
                "{}: {covered} vs {}",
                pattern.name,
                pattern.area()
            );
        }
    }

    #[test]
    fn every_triangle_is_counter_clockwise() {
        let mesh = mesh(&l_shape(), 0.03);
        assert!(triangles(&mesh).iter().all(|t| triangle_area(&mesh, t) > 0.0));
    }

    #[test]
    fn every_outline_segment_is_a_mesh_edge() {
        for pattern in [rectangle(0.5, 0.3), l_shape()] {
            let mesh = mesh(&pattern, 0.025);
            let edges = edges(&mesh);
            for chain in &mesh.edge_vertices {
                for pair in chain.windows(2) {
                    let key = if pair[0] < pair[1] {
                        [pair[0], pair[1]]
                    } else {
                        [pair[1], pair[0]]
                    };
                    assert!(
                        edges.contains(&key),
                        "{}: missing outline segment {pair:?}",
                        pattern.name
                    );
                }
            }
        }
    }

    #[test]
    fn edge_chains_run_corner_to_corner_with_the_requested_segments() {
        let pattern = rectangle(0.5, 0.3);
        let mesh = mesh_pattern(&pattern, 0.05, &[10, 3, 7, 4]);
        assert_eq!(
            mesh.edge_vertices.iter().map(Vec::len).collect::<Vec<_>>(),
            [11, 4, 8, 5]
        );
        for (edge, chain) in mesh.edge_vertices.iter().enumerate() {
            let (start, end) = pattern.edge(edge);
            assert_eq!(mesh.points[chain[0] as usize], start);
            assert!(mesh.points[*chain.last().unwrap() as usize].abs_diff_eq(end, 1e-6));
        }
    }

    #[test]
    fn segment_count_ignores_float_noise() {
        assert_eq!(segments_for(0.3, 0.03), 10);
        assert_eq!(segments_for(0.31, 0.03), 11);
        assert_eq!(segments_for(0.0, 0.03), 1);
    }

    #[test]
    fn every_vertex_is_used() {
        let mesh = mesh(&l_shape(), 0.02);
        let used: HashSet<u32> = mesh.indices.iter().copied().collect();
        assert_eq!(used.len(), mesh.points.len());
    }

    #[test]
    fn triangles_are_listed_in_rows_from_the_bottom() {
        let mesh = mesh(&rectangle(0.5, 0.5), 0.05);
        let rows: Vec<i32> = triangles(&mesh)
            .iter()
            .map(|triangle| (centroid(&mesh.points, triangle).y / 0.05).floor() as i32)
            .collect();
        assert!(rows.is_sorted(), "{rows:?}");
    }

    #[test]
    fn triangle_size_follows_the_spacing() {
        let coarse = mesh(&rectangle(0.5, 0.5), 0.05).indices.len();
        let fine = mesh(&rectangle(0.5, 0.5), 0.025).indices.len();
        // Halving the spacing roughly quadruples the triangle count.
        assert!((3.0..5.0).contains(&(fine as f32 / coarse as f32)), "{coarse} → {fine}");
    }
}

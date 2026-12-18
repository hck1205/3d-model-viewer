use glam::Vec3;

use super::{Placement, Seam, SeamEdge};
use crate::ClothMesh;
use crate::pattern::{Pattern, PatternMesh, mesh_pattern, segments_for};

/// A pattern piece and where it starts out.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub pattern: Pattern,
    pub placement: Placement,
}

/// Pattern pieces and the seams that join them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Garment {
    pub pieces: Vec<Piece>,
    pub seams: Vec<Seam>,
}

/// A garment turned into one simulation mesh plus the stitches that pull
/// its seams closed.
#[derive(Debug, Clone, PartialEq)]
pub struct SewnGarment {
    /// Every piece, placed in 3D; the rest shape is each flat pattern and
    /// UVs are pattern coordinates in metres.
    pub cloth: ClothMesh,
    /// Vertex pairs to join, one per seam vertex.
    pub stitches: Vec<[u32; 2]>,
}

impl SewnGarment {
    /// A garment made of one piece with nothing to sew, such as a poncho.
    pub fn seamless(cloth: ClothMesh) -> Self {
        Self {
            cloth,
            stitches: Vec::new(),
        }
    }
}

impl Garment {
    /// Meshes every piece with triangles about `spacing` metres across and
    /// pairs up the vertices along each seam.
    pub fn sew(&self, spacing: f32) -> SewnGarment {
        let segments = self.edge_segments(spacing);
        let mut cloth = ClothMesh::default();
        let mut chains: Vec<Vec<Vec<u32>>> = Vec::with_capacity(self.pieces.len());

        for (piece, piece_segments) in self.pieces.iter().zip(&segments) {
            let mesh = mesh_pattern(&piece.pattern, spacing, piece_segments);
            let base = cloth.append(&piece_cloth(&mesh, piece.placement));
            chains.push(offset_chains(&mesh.edge_vertices, base));
        }

        let chain = |edge: SeamEdge| &chains[edge.piece][edge.edge];
        let stitches = self
            .seams
            .iter()
            .flat_map(|seam| Seam::stitch(chain(seam.first), chain(seam.second)))
            .collect();
        SewnGarment { cloth, stitches }
    }

    /// Segments per edge: enough for `spacing`, and equal on both sides of
    /// every seam so that its vertices pair up one to one.
    fn edge_segments(&self, spacing: f32) -> Vec<Vec<u32>> {
        let mut segments: Vec<Vec<u32>> = self
            .pieces
            .iter()
            .map(|piece| {
                (0..piece.pattern.edge_count())
                    .map(|edge| segments_for(piece.pattern.edge_length(edge), spacing))
                    .collect()
            })
            .collect();
        for seam in &self.seams {
            let [first, second] = [seam.first, seam.second].map(|edge| segments[edge.piece][edge.edge]);
            let shared = first.max(second);
            segments[seam.first.piece][seam.first.edge] = shared;
            segments[seam.second.piece][seam.second.edge] = shared;
        }
        segments
    }
}

fn piece_cloth(mesh: &PatternMesh, placement: Placement) -> ClothMesh {
    ClothMesh {
        positions: mesh.points.iter().map(|&point| placement.place(point)).collect(),
        rest_positions: mesh.points.iter().map(|point| point.extend(0.0)).collect::<Vec<Vec3>>(),
        uvs: mesh.points.clone(),
        indices: mesh.indices.clone(),
    }
}

fn offset_chains(chains: &[Vec<u32>], base: u32) -> Vec<Vec<u32>> {
    chains
        .iter()
        .map(|chain| chain.iter().map(|index| base + index).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// Two 0.4 × 0.3 m rectangles, one in front of the other, sewn along
    /// both sides into a tube.
    fn tube() -> Garment {
        let rectangle = |name: &str| {
            Pattern::new(
                name,
                vec![
                    Vec2::new(-0.2, 0.0),
                    Vec2::new(0.2, 0.0),
                    Vec2::new(0.2, 0.3),
                    Vec2::new(-0.2, 0.3),
                ],
            )
        };
        Garment {
            pieces: vec![
                Piece {
                    pattern: rectangle("front"),
                    placement: Placement::front(Vec3::new(0.0, 1.0, 0.1)),
                },
                Piece {
                    pattern: rectangle("back"),
                    placement: Placement::back(Vec3::new(0.0, 1.0, -0.1)),
                },
            ],
            // Right side of the front to the (mirrored) left side of the back, and vice versa.
            seams: vec![
                Seam::new(SeamEdge::new(0, 1), SeamEdge::new(1, 3)),
                Seam::new(SeamEdge::new(0, 3), SeamEdge::new(1, 1)),
            ],
        }
    }

    #[test]
    fn stitched_vertices_face_each_other_across_the_gap() {
        let sewn = tube().sew(0.03);
        assert!(!sewn.stitches.is_empty());
        for [a, b] in &sewn.stitches {
            let (a, b) = (sewn.cloth.positions[*a as usize], sewn.cloth.positions[*b as usize]);
            // Same side, same height: only the front-back gap separates them.
            assert!((a.x - b.x).abs() < 1e-5 && (a.y - b.y).abs() < 1e-5, "{a} vs {b}");
            assert!((a.z - b.z).abs() > 0.19);
        }
    }

    #[test]
    fn each_seam_contributes_one_stitch_per_edge_vertex() {
        let sewn = tube().sew(0.03);
        // Side edges are 0.3 m: 10 segments, 11 vertices, on each of two seams.
        assert_eq!(sewn.stitches.len(), 22);
    }

    #[test]
    fn rest_shape_is_the_flat_pattern() {
        let sewn = tube().sew(0.05);
        assert!(sewn.cloth.rest_positions.iter().all(|p| p.z == 0.0));
        let area: f32 = sewn.cloth.vertex_areas().iter().sum();
        assert!((area - 2.0 * 0.4 * 0.3).abs() < 1e-4, "{area}");
    }

    #[test]
    fn sewn_edges_get_matching_vertex_counts() {
        let mut garment = tube();
        // Make the back's sewn edge longer: both sides must still pair one to one.
        garment.pieces[1].pattern.corners[0].y = -0.15;
        garment.pieces[1].pattern.corners[3].y = 0.45;
        let sewn = garment.sew(0.03);
        assert_eq!(sewn.stitches.len() % 2, 0);
        assert!(sewn.stitches.iter().all(|[a, b]| a != b));
    }
}

use std::collections::HashMap;

/// Which particles the solver connects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Topology {
    /// Every triangle edge once: resists stretching.
    pub edges: Vec<[u32; 2]>,
    /// For each edge shared by two triangles, the two vertices opposite it.
    /// Keeping their distance resists folding along that edge.
    pub bending_pairs: Vec<[u32; 2]>,
}

impl Topology {
    pub fn from_triangles(indices: &[u32]) -> Self {
        let mut opposite_by_edge: HashMap<[u32; 2], u32> = HashMap::with_capacity(indices.len());
        let mut topology = Self::default();

        let (triangles, _) = indices.as_chunks::<3>();
        for triangle in triangles {
            for corner in 0..3 {
                let (from, to, opposite) = (triangle[corner], triangle[(corner + 1) % 3], triangle[(corner + 2) % 3]);
                let edge = if from < to { [from, to] } else { [to, from] };
                match opposite_by_edge.insert(edge, opposite) {
                    None => topology.edges.push(edge),
                    Some(other_opposite) => topology.bending_pairs.push([other_opposite, opposite]),
                }
            }
        }
        topology
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_triangle_has_three_edges_and_no_hinge() {
        let topology = Topology::from_triangles(&[0, 1, 2]);
        assert_eq!(topology.edges.len(), 3);
        assert!(topology.bending_pairs.is_empty());
    }

    #[test]
    fn shared_edge_is_listed_once_and_becomes_a_hinge() {
        // Quad 0-1-3-2 split along 1-2.
        let topology = Topology::from_triangles(&[0, 2, 1, 1, 2, 3]);
        assert_eq!(topology.edges.len(), 5);
        assert_eq!(topology.bending_pairs, [[0, 3]]);
    }

    #[test]
    fn grid_counts_match_eulers_formula() {
        let mesh = crate::Sheet::square(1.0, 3).build(glam::Vec3::ZERO);
        let topology = Topology::from_triangles(&mesh.indices);
        // 3x3 quads: 24 horizontal/vertical edges + 9 diagonals; interior edges = 33 - 12 boundary.
        assert_eq!(topology.edges.len(), 33);
        assert_eq!(topology.bending_pairs.len(), 21);
    }
}

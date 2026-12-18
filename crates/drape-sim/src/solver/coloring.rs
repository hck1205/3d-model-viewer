use std::ops::Range;

/// Constraints sorted into groups in which no two share a particle, so each
/// group can be solved in parallel (one GPU dispatch per group) with the
/// same result as solving it one constraint at a time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coloring {
    /// Constraint indices, group after group; within a group in the
    /// original order.
    pub order: Vec<u32>,
    /// Each group's span of `order`.
    pub groups: Vec<Range<u32>>,
}

/// Most groups one particle can take part in; far above what cloth needs
/// (a vertex of a triangle mesh is in about twenty constraints).
const MAX_GROUPS: usize = 128;

impl Coloring {
    /// Greedy colouring: each constraint joins the first group that neither
    /// of its particles is in yet. Triangle meshes need about as many groups
    /// as the busiest particle has constraints.
    ///
    /// # Panics
    /// If a particle is in more than 128 constraints.
    pub fn of_pairs(pairs: &[[u32; 2]]) -> Self {
        let particle_count = pairs.iter().flatten().max().map_or(0, |&highest| highest as usize + 1);
        let mut taken = vec![0u128; particle_count];
        let colors: Vec<usize> = pairs
            .iter()
            .map(|&[a, b]| {
                let (a, b) = (a as usize, b as usize);
                let color = (taken[a] | taken[b]).trailing_ones() as usize;
                assert!(
                    color < MAX_GROUPS,
                    "a particle is in more than {MAX_GROUPS} constraints"
                );
                taken[a] |= 1 << color;
                taken[b] |= 1 << color;
                color
            })
            .collect();
        Self::from_colors(&colors)
    }

    fn from_colors(colors: &[usize]) -> Self {
        let group_count = colors.iter().max().map_or(0, |&max| max + 1);
        let mut order: Vec<u32> = (0..colors.len() as u32).collect();
        order.sort_by_key(|&index| colors[index as usize]); // stable: keeps the original order within a group
        let mut sizes = vec![0u32; group_count];
        for &color in colors {
            sizes[color] += 1;
        }
        let mut start = 0;
        let groups = sizes
            .into_iter()
            .map(|size| {
                start += size;
                start - size..start
            })
            .collect();
        Self { order, groups }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn assert_independent(pairs: &[[u32; 2]], coloring: &Coloring) {
        for group in &coloring.groups {
            let mut seen = HashSet::new();
            for &index in &coloring.order[group.start as usize..group.end as usize] {
                for particle in pairs[index as usize] {
                    assert!(seen.insert(particle), "particle {particle} twice in group {group:?}");
                }
            }
        }
    }

    #[test]
    fn a_chain_alternates_between_two_groups() {
        let pairs = [[0, 1], [1, 2], [2, 3], [3, 4]];
        let coloring = Coloring::of_pairs(&pairs);
        assert_eq!(coloring.groups.len(), 2);
        assert_eq!(coloring.order, [0, 2, 1, 3]);
        assert_eq!(coloring.groups, [0..2, 2..4]);
    }

    #[test]
    fn every_constraint_is_listed_once() {
        let mesh = crate::Sheet::square(1.0, 6).build(glam::Vec3::ZERO);
        let topology = crate::Topology::from_triangles(&mesh.indices);
        let coloring = Coloring::of_pairs(&topology.edges);
        let mut order = coloring.order.clone();
        order.sort_unstable();
        assert_eq!(order, (0..topology.edges.len() as u32).collect::<Vec<_>>());
    }

    #[test]
    fn groups_never_share_a_particle() {
        let mesh = crate::Sheet::square(1.0, 6).build(glam::Vec3::ZERO);
        let topology = crate::Topology::from_triangles(&mesh.indices);
        let pairs: Vec<[u32; 2]> = topology.edges.iter().chain(&topology.bending_pairs).copied().collect();
        let coloring = Coloring::of_pairs(&pairs);
        assert_independent(&pairs, &coloring);
        // A grid vertex has 6 edges and up to 6 bending partners.
        assert!(coloring.groups.len() <= 16, "{} groups", coloring.groups.len());
    }

    #[test]
    fn no_constraints_need_no_groups() {
        let coloring = Coloring::of_pairs(&[]);
        assert!(coloring.groups.is_empty() && coloring.order.is_empty());
    }
}

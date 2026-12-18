use std::ops::Range;

use glam::Vec3A;

use super::coloring::Coloring;

/// Seam stitches: vertex pairs pulled together until they coincide.
///
/// Pattern pieces start apart, so a rigid zero-length constraint would snap
/// a seam shut in one substep and fling the cloth through the body. Each
/// stitch instead closes by at most `max_step` per substep, like a seam
/// being drawn tight; once closed it holds rigidly.
///
/// Pairs are stored in groups that share no particle, like
/// [`DistanceConstraints`](super::DistanceConstraints).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stitches {
    pairs: Vec<[u32; 2]>,
    groups: Vec<Range<u32>>,
}

impl Stitches {
    pub fn new(pairs: &[[u32; 2]]) -> Self {
        let coloring = Coloring::of_pairs(pairs);
        Self {
            pairs: coloring.order.iter().map(|&index| pairs[index as usize]).collect(),
            groups: coloring.groups,
        }
    }

    /// Every pair, group after group.
    pub fn pairs(&self) -> &[[u32; 2]] {
        &self.pairs
    }

    /// Spans of [`pairs`](Self::pairs) that share no particle.
    pub fn groups(&self) -> &[Range<u32>] {
        &self.groups
    }

    pub fn len(&self) -> usize {
        self.pairs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    pub fn solve(&self, positions: &mut [Vec3A], inverse_masses: &[f32], max_step: f32) {
        for &[a, b] in &self.pairs {
            let (a, b) = (a as usize, b as usize);
            let (weight_a, weight_b) = (inverse_masses[a], inverse_masses[b]);
            let total_weight = weight_a + weight_b;
            let gap = positions[b] - positions[a];
            let length = gap.length();
            if total_weight == 0.0 || length <= f32::EPSILON {
                continue;
            }
            let closing = gap * (length.min(max_step) / (length * total_weight));
            positions[a] += closing * weight_a;
            positions[b] -= closing * weight_b;
        }
    }

    /// The widest gap still open, in metres.
    pub fn widest_gap(&self, positions: &[Vec3A]) -> f32 {
        self.pairs
            .iter()
            .map(|&[a, b]| positions[a as usize].distance(positions[b as usize]))
            .fold(0.0, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart() -> Vec<Vec3A> {
        vec![Vec3A::ZERO, Vec3A::new(1.0, 0.0, 0.0)]
    }

    #[test]
    fn a_wide_gap_closes_by_at_most_the_step() {
        let mut positions = apart();
        Stitches::new(&[[0, 1]]).solve(&mut positions, &[1.0, 1.0], 0.1);
        assert!((positions[0].distance(positions[1]) - 0.9).abs() < 1e-6);
        assert!((positions[0].x - 0.05).abs() < 1e-6);
    }

    #[test]
    fn a_narrow_gap_closes_completely() {
        let mut positions = vec![Vec3A::ZERO, Vec3A::new(0.01, 0.0, 0.0)];
        Stitches::new(&[[0, 1]]).solve(&mut positions, &[1.0, 1.0], 0.1);
        assert!(positions[0].distance(positions[1]) < 1e-6);
    }

    #[test]
    fn a_pinned_side_stays_put() {
        let mut positions = apart();
        Stitches::new(&[[0, 1]]).solve(&mut positions, &[0.0, 1.0], 0.25);
        assert_eq!(positions[0], Vec3A::ZERO);
        assert!((positions[1].x - 0.75).abs() < 1e-6);
    }

    #[test]
    fn widest_gap_reports_the_largest_distance() {
        let positions = vec![Vec3A::ZERO, Vec3A::X, Vec3A::new(0.0, 3.0, 0.0)];
        assert_eq!(Stitches::new(&[[0, 1], [0, 2]]).widest_gap(&positions), 3.0);
    }
}

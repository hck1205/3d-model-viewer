use std::ops::Range;

use glam::Vec3A;

use super::coloring::Coloring;

/// Two particles that try to stay `rest_length` apart.
///
/// Endpoints and length sit together (12 bytes), so the solver reads each
/// constraint from a single cache line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    pub a: u32,
    pub b: u32,
    pub rest_length: f32,
}

/// A set of particle pairs that try to keep their rest distance.
///
/// Used for both stretch (triangle edges) and bending (across hinges); only
/// the compliance differs.
///
/// Links are stored in groups that share no particle (see [`Coloring`]):
/// a GPU solves each group in one parallel dispatch, and the CPU walks the
/// same order, so both compute the same result. Within a pass, consecutive
/// links are independent, which also lets the CPU overlap their work.
#[derive(Debug, Clone, PartialEq)]
pub struct DistanceConstraints {
    links: Vec<Link>,
    groups: Vec<Range<u32>>,
    compliance: f32,
}

impl DistanceConstraints {
    /// Takes each pair's distance in `positions` (the rest shape) as its rest length.
    pub fn new(pairs: &[[u32; 2]], positions: &[Vec3A], compliance: f32) -> Self {
        let coloring = Coloring::of_pairs(pairs);
        let links = coloring
            .order
            .iter()
            .map(|&index| {
                let [a, b] = pairs[index as usize];
                Link {
                    a,
                    b,
                    rest_length: positions[a as usize].distance(positions[b as usize]),
                }
            })
            .collect();
        Self {
            links,
            groups: coloring.groups,
            compliance,
        }
    }

    pub fn len(&self) -> usize {
        self.links.len()
    }

    pub fn is_empty(&self) -> bool {
        self.links.is_empty()
    }

    /// Every link, group after group.
    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// Spans of [`links`](Self::links) that share no particle.
    pub fn groups(&self) -> &[Range<u32>] {
        &self.groups
    }

    /// Inverse stiffness, in m/N.
    pub fn compliance(&self) -> f32 {
        self.compliance
    }

    /// One Gauss–Seidel pass of XPBD. With a single pass per substep the
    /// accumulated multiplier starts at zero, so it need not be stored.
    ///
    /// The order stays fixed: alternating it between substeps flips the sign
    /// of the leftover error each time, which the position-derived velocities
    /// turn into oscillation that visibly softens stiff fabric.
    pub fn solve(&self, positions: &mut [Vec3A], inverse_masses: &[f32], dt: f32) {
        let alpha = self.compliance / (dt * dt);
        for link in &self.links {
            project(link, positions, inverse_masses, alpha);
        }
    }
}

/// Moves both ends of `link` towards its rest length, weighted by inverse mass.
fn project(link: &Link, positions: &mut [Vec3A], inverse_masses: &[f32], alpha: f32) {
    let (a, b) = (link.a as usize, link.b as usize);
    let (weight_a, weight_b) = (inverse_masses[a], inverse_masses[b]);
    let total_weight = weight_a + weight_b;
    if total_weight == 0.0 {
        return;
    }

    let delta = positions[b] - positions[a];
    let length = delta.length();
    if length <= f32::EPSILON {
        return;
    }
    let violation = length - link.rest_length;
    let correction = delta * (-violation / ((total_weight + alpha) * length));
    positions[a] -= correction * weight_a;
    positions[b] += correction * weight_b;
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const UNIT_PAIR: [Vec3A; 2] = [Vec3A::ZERO, Vec3A::X];

    fn unit_link(compliance: f32) -> DistanceConstraints {
        DistanceConstraints::new(&[[0, 1]], &UNIT_PAIR, compliance)
    }

    fn solved(compliance: f32, mut positions: Vec<Vec3A>, inverse_masses: [f32; 2]) -> Vec<Vec3A> {
        unit_link(compliance).solve(&mut positions, &inverse_masses, DT);
        positions
    }

    fn stretched() -> Vec<Vec3A> {
        vec![Vec3A::ZERO, Vec3A::new(2.0, 0.0, 0.0)]
    }

    #[test]
    fn links_are_stored_in_independent_groups() {
        let chain = [Vec3A::ZERO, Vec3A::X, Vec3A::X * 2.0, Vec3A::X * 3.0];
        let constraints = DistanceConstraints::new(&[[0, 1], [1, 2], [2, 3]], &chain, 0.0);
        assert_eq!(constraints.groups(), [0..2, 2..3]);
        let firsts: Vec<u32> = constraints.links().iter().map(|link| link.a).collect();
        assert_eq!(firsts, [0, 2, 1]);
    }

    #[test]
    fn rest_length_is_taken_from_the_initial_positions() {
        assert_eq!(unit_link(0.0).links[0].rest_length, 1.0);
    }

    #[test]
    fn rigid_constraint_restores_the_rest_length_in_one_pass() {
        let positions = solved(0.0, stretched(), [1.0, 1.0]);
        assert!((positions[0].distance(positions[1]) - 1.0).abs() < 1e-6);
        assert_eq!(positions[0], Vec3A::new(0.5, 0.0, 0.0));
    }

    #[test]
    fn heavier_particle_moves_less() {
        let positions = solved(0.0, stretched(), [1.0, 0.25]);
        let moved_a = positions[0].x;
        let moved_b = 2.0 - positions[1].x;
        assert!((moved_a - 4.0 * moved_b).abs() < 1e-5);
    }

    #[test]
    fn pinned_particle_does_not_move() {
        let positions = solved(0.0, stretched(), [0.0, 1.0]);
        assert_eq!(positions[0], Vec3A::ZERO);
        assert!((positions[1].x - 1.0).abs() < 1e-6);
    }

    #[test]
    fn compliant_constraint_corrects_only_part_of_the_error() {
        let positions = solved(1e-3, stretched(), [1.0, 1.0]);
        let length = positions[0].distance(positions[1]);
        assert!(length > 1.0 && length < 2.0, "{length}");
    }

    #[test]
    fn compressed_pair_is_pushed_apart() {
        let positions = solved(0.0, vec![Vec3A::ZERO, Vec3A::new(0.5, 0.0, 0.0)], [1.0, 1.0]);
        assert!((positions[0].distance(positions[1]) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn coincident_particles_are_skipped_without_nan() {
        let positions = solved(0.0, vec![Vec3A::ZERO, Vec3A::ZERO], [1.0, 1.0]);
        assert!(positions.iter().all(|p| p.is_finite()));
    }
}

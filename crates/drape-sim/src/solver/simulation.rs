use glam::{Vec3, Vec3A};

use super::contacts::{ContactSettings, resolve_contacts};
use super::distance::DistanceConstraints;
use super::particles::Particles;
use super::phase::Phase;
use super::rest_detector::RestDetector;
use super::stitches::Stitches;
use crate::{Body, ClothMesh, Fabric, SewnGarment, SimulationSettings, Topology};

/// Cloth falling onto, and settling over, a body; pattern pieces are sewn
/// together on the way.
#[derive(Debug, Clone)]
pub struct ClothSimulation {
    particles: Particles,
    initial_positions: Vec<Vec3A>,
    stretch: DistanceConstraints,
    bending: DistanceConstraints,
    stitches: Stitches,
    body: Body,
    contact: ContactSettings,
    settings: SimulationSettings,
    rest: RestDetector,
    phase: Phase,
}

impl ClothSimulation {
    /// Starts motionless at `mesh.positions`; stretch and bending resist
    /// departures from `mesh.rest_positions`.
    pub fn new(mesh: &ClothMesh, fabric: Fabric, body: Body, settings: SimulationSettings) -> Self {
        let particles = Particles::from_mesh(mesh, fabric.areal_density);
        let topology = Topology::from_triangles(&mesh.indices);
        let rest: Vec<Vec3A> = mesh.rest_positions.iter().copied().map(Vec3A::from).collect();
        Self {
            stretch: DistanceConstraints::new(&topology.edges, &rest, fabric.stretch_compliance),
            bending: DistanceConstraints::new(&topology.bending_pairs, &rest, fabric.bend_compliance),
            stitches: Stitches::default(),
            initial_positions: particles.positions.clone(),
            particles,
            body,
            contact: ContactSettings {
                thickness: settings.thickness,
                friction: fabric.friction,
            },
            rest: RestDetector::new(settings.rest_speed, settings.rest_duration, settings.max_duration),
            settings,
            phase: Phase::start(false),
        }
    }

    /// Starts with `garment`'s pieces where they were placed: its seams are
    /// sewn shut first, then it drapes. A seamless garment drapes at once.
    pub fn for_garment(garment: &SewnGarment, fabric: Fabric, body: Body, settings: SimulationSettings) -> Self {
        let mut simulation = Self::new(&garment.cloth, fabric, body, settings);
        simulation.stitches = Stitches::new(garment.stitches.clone());
        simulation.phase = Phase::start(!simulation.stitches.is_empty());
        simulation
    }

    /// True while seams are still being drawn closed.
    pub fn is_sewing(&self) -> bool {
        self.phase.is_sewing()
    }

    /// Advances by `dt` seconds, split into the configured substeps.
    /// Does nothing once the cloth is at rest.
    pub fn step(&mut self, dt: f32) {
        if self.is_at_rest() || dt <= 0.0 {
            return;
        }
        let substeps = self.settings.substeps.max(1);
        let substep = dt / substeps as f32;
        let gravity = Vec3A::from(self.settings.gravity) * self.phase.gravity_scale(&self.settings);
        let damping = self.phase.damping(&self.settings);

        for _ in 0..substeps {
            self.substep(substep, gravity, damping);
        }
        // Rest is judged only once the garment hangs freely, not while sewing.
        if !self.is_sewing() {
            self.rest.observe(&self.particles.positions, dt);
        }
        let (stitches, positions, thickness) = (&self.stitches, &self.particles.positions, self.settings.thickness);
        self.phase
            .advance(dt, &self.settings, || stitches.widest_gap(positions) < thickness);
    }

    /// One XPBD substep.
    fn substep(&mut self, dt: f32, gravity: Vec3A, damping: f32) {
        let particles = &mut self.particles;
        particles.predict(gravity, dt);
        self.stretch
            .solve(&mut particles.positions, &particles.inverse_masses, dt);
        self.bending
            .solve(&mut particles.positions, &particles.inverse_masses, dt);
        self.stitches.solve(
            &mut particles.positions,
            &particles.inverse_masses,
            self.settings.seam_closing_speed * dt,
        );
        resolve_contacts(
            &mut particles.positions,
            &particles.previous,
            &particles.inverse_masses,
            &self.body,
            self.contact,
        );
        particles.update_velocities(dt, damping);
    }

    /// True once the cloth has settled (or the time limit has passed).
    pub fn is_at_rest(&self) -> bool {
        self.rest.is_at_rest()
    }

    /// Puts the cloth back where it started, motionless.
    pub fn reset(&mut self) {
        self.particles.reset_to(&self.initial_positions);
        self.rest.reset();
        self.phase = Phase::start(!self.stitches.is_empty());
    }

    pub fn positions(&self) -> impl ExactSizeIterator<Item = Vec3> + '_ {
        self.particles.positions.iter().copied().map(Vec3::from)
    }

    pub fn particle_count(&self) -> usize {
        self.particles.len()
    }

    /// Stretch, bending and stitch constraints solved per substep.
    pub fn constraint_count(&self) -> usize {
        self.stretch.len() + self.bending.len() + self.stitches.len()
    }

    /// The widest seam gap still open, in metres (zero without stitches).
    pub fn widest_seam_gap(&self) -> f32 {
        self.stitches.widest_gap(&self.particles.positions)
    }
}

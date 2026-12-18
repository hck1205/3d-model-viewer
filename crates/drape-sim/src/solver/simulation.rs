use glam::{Vec3, Vec3A};

use super::contacts::{ContactSettings, resolve_contacts};
use super::distance::DistanceConstraints;
use super::particles::Particles;
use super::progress::SimulationProgress;
use super::rest_detector::{RestCheck, max_displacement};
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
    progress: SimulationProgress,
    /// Positions at the start of the current rest window.
    window_start: Vec<Vec3A>,
}

/// The model a [`ClothSimulation`] runs, for other solver backends (such as
/// a GPU solver) to reproduce it exactly.
#[derive(Debug, Clone, Copy)]
pub struct SimulationParts<'a> {
    pub initial_positions: &'a [Vec3A],
    /// Zero for pinned particles.
    pub inverse_masses: &'a [f32],
    pub stretch: &'a DistanceConstraints,
    pub bending: &'a DistanceConstraints,
    pub stitches: &'a Stitches,
    pub body: &'a Body,
    pub friction: f32,
    pub settings: &'a SimulationSettings,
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
            progress: SimulationProgress::new(&settings, false),
            window_start: Vec::new(),
            settings,
        }
    }

    /// Starts with `garment`'s pieces where they were placed: its seams are
    /// sewn shut first, then it drapes. A seamless garment drapes at once.
    pub fn for_garment(garment: &SewnGarment, fabric: Fabric, body: Body, settings: SimulationSettings) -> Self {
        let mut simulation = Self::new(&garment.cloth, fabric, body, settings);
        simulation.stitches = Stitches::new(&garment.stitches);
        simulation.progress = SimulationProgress::new(&settings, !simulation.stitches.is_empty());
        simulation
    }

    /// True while seams are still being drawn closed.
    pub fn is_sewing(&self) -> bool {
        self.progress.is_sewing()
    }

    /// Advances by `dt` seconds, split into the configured substeps.
    /// Does nothing once the cloth is at rest.
    pub fn step(&mut self, dt: f32) {
        if self.is_at_rest() || dt <= 0.0 {
            return;
        }
        let substeps = self.settings.substeps.max(1);
        let substep = dt / substeps as f32;
        let forces = self.progress.forces(&self.settings);
        for _ in 0..substeps {
            self.substep(substep, forces.gravity, forces.damping);
        }

        let (stitches, positions, thickness) = (&self.stitches, &self.particles.positions, self.settings.thickness);
        let rest_check = self
            .progress
            .finish_step(dt, &self.settings, || stitches.widest_gap(positions) < thickness);
        self.answer(rest_check);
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

    fn answer(&mut self, rest_check: RestCheck) {
        let positions = &self.particles.positions;
        match rest_check {
            RestCheck::Continue => {}
            RestCheck::Snapshot => self.window_start.clone_from(positions),
            RestCheck::MeasureAndSnapshot { seconds } => {
                self.progress
                    .conclude_rest_window(max_displacement(&self.window_start, positions), seconds);
                self.window_start.clone_from(positions);
            }
        }
    }

    /// True once the cloth has settled (or the time limit has passed).
    pub fn is_at_rest(&self) -> bool {
        self.progress.is_at_rest()
    }

    /// Puts the cloth back where it started, motionless.
    pub fn reset(&mut self) {
        self.particles.reset_to(&self.initial_positions);
        self.progress.reset();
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

    /// What this simulation is made of, for other solver backends.
    pub fn parts(&self) -> SimulationParts<'_> {
        SimulationParts {
            initial_positions: &self.initial_positions,
            inverse_masses: &self.particles.inverse_masses,
            stretch: &self.stretch,
            bending: &self.bending,
            stitches: &self.stitches,
            body: &self.body,
            friction: self.contact.friction,
            settings: &self.settings,
        }
    }

    /// The widest seam gap still open, in metres (zero without stitches).
    pub fn widest_seam_gap(&self) -> f32 {
        self.stitches.widest_gap(&self.particles.positions)
    }
}

use glam::{Vec3, Vec3A};

use super::contacts::{ContactSettings, resolve_contacts};
use super::distance::DistanceConstraints;
use super::particles::Particles;
use super::rest_detector::RestDetector;
use crate::{Body, ClothMesh, Fabric, SimulationSettings, Topology};

/// One piece of cloth falling onto, and settling over, a body.
#[derive(Debug, Clone)]
pub struct ClothSimulation {
    particles: Particles,
    initial_positions: Vec<Vec3A>,
    stretch: DistanceConstraints,
    bending: DistanceConstraints,
    body: Body,
    contact: ContactSettings,
    settings: SimulationSettings,
    rest: RestDetector,
}

impl ClothSimulation {
    /// Starts at rest in `mesh`'s shape; the mesh also defines rest lengths.
    pub fn new(mesh: &ClothMesh, fabric: Fabric, body: Body, settings: SimulationSettings) -> Self {
        let particles = Particles::from_mesh(mesh, fabric.areal_density);
        let topology = Topology::from_triangles(&mesh.indices);
        Self {
            stretch: DistanceConstraints::new(&topology.edges, &particles.positions, fabric.stretch_compliance),
            bending: DistanceConstraints::new(&topology.bending_pairs, &particles.positions, fabric.bend_compliance),
            initial_positions: particles.positions.clone(),
            particles,
            body,
            contact: ContactSettings {
                thickness: settings.thickness,
                friction: fabric.friction,
            },
            rest: RestDetector::new(settings.rest_speed, settings.rest_duration, settings.max_duration),
            settings,
        }
    }

    /// Advances by `dt` seconds, split into the configured substeps.
    /// Does nothing once the cloth is at rest.
    pub fn step(&mut self, dt: f32) {
        if self.is_at_rest() || dt <= 0.0 {
            return;
        }
        let substeps = self.settings.substeps.max(1);
        let substep = dt / substeps as f32;
        let gravity = Vec3A::from(self.settings.gravity);

        let mut max_speed = 0.0;
        for _ in 0..substeps {
            max_speed = self.substep(substep, gravity);
        }
        self.rest.observe(max_speed, dt);
    }

    /// One XPBD substep. Returns the fastest particle speed after it.
    fn substep(&mut self, dt: f32, gravity: Vec3A) -> f32 {
        let particles = &mut self.particles;
        particles.predict(gravity, dt);
        self.stretch.solve(&mut particles.positions, &particles.inverse_masses, dt);
        self.bending.solve(&mut particles.positions, &particles.inverse_masses, dt);
        resolve_contacts(
            &mut particles.positions,
            &particles.previous,
            &particles.inverse_masses,
            &self.body,
            self.contact,
        );
        particles.update_velocities(dt, self.settings.air_damping)
    }

    /// True once the cloth has settled (or the time limit has passed).
    pub fn is_at_rest(&self) -> bool {
        self.rest.is_at_rest()
    }

    /// Puts the cloth back where it started, motionless.
    pub fn reset(&mut self) {
        self.particles.reset_to(&self.initial_positions);
        self.rest.reset();
    }

    pub fn positions(&self) -> impl ExactSizeIterator<Item = Vec3> + '_ {
        self.particles.positions.iter().copied().map(Vec3::from)
    }

    pub fn particle_count(&self) -> usize {
        self.particles.len()
    }

    /// Stretch plus bending constraints solved per substep.
    pub fn constraint_count(&self) -> usize {
        self.stretch.len() + self.bending.len()
    }
}

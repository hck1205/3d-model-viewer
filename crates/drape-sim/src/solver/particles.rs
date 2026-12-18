use glam::Vec3A;

use crate::ClothMesh;

/// Particle state in structure-of-arrays layout: each pass streams through
/// only the arrays it needs, and `Vec3A` keeps every vector SIMD-aligned.
#[derive(Debug, Clone, PartialEq)]
pub struct Particles {
    pub positions: Vec<Vec3A>,
    /// Positions at the start of the current substep.
    pub previous: Vec<Vec3A>,
    pub velocities: Vec<Vec3A>,
    /// Zero for pinned particles, which never move.
    pub inverse_masses: Vec<f32>,
}

impl Particles {
    /// Particles at rest in the mesh's shape, with mass lumped from the
    /// surface area around each vertex.
    pub fn from_mesh(mesh: &ClothMesh, areal_density: f32) -> Self {
        let positions: Vec<Vec3A> = mesh.positions.iter().copied().map(Vec3A::from).collect();
        let inverse_masses = mesh
            .vertex_areas()
            .into_iter()
            .map(|area| {
                let mass = area * areal_density;
                if mass > 0.0 { 1.0 / mass } else { 0.0 }
            })
            .collect();
        Self {
            previous: positions.clone(),
            velocities: vec![Vec3A::ZERO; positions.len()],
            positions,
            inverse_masses,
        }
    }

    pub fn len(&self) -> usize {
        self.positions.len()
    }

    /// Places every particle at `positions`, motionless.
    pub fn reset_to(&mut self, positions: &[Vec3A]) {
        self.positions.copy_from_slice(positions);
        self.previous.copy_from_slice(positions);
        self.velocities.fill(Vec3A::ZERO);
    }

    /// Explicit prediction: free particles accelerate and move.
    pub fn predict(&mut self, gravity: Vec3A, dt: f32) {
        for index in 0..self.len() {
            self.previous[index] = self.positions[index];
            if self.inverse_masses[index] > 0.0 {
                self.velocities[index] += gravity * dt;
                self.positions[index] += self.velocities[index] * dt;
            }
        }
    }

    /// Derives velocities from the corrected positions (the PBD velocity update)
    /// and applies air damping. Returns the fastest particle speed.
    pub fn update_velocities(&mut self, dt: f32, damping: f32) -> f32 {
        let keep = (1.0 - damping * dt).max(0.0);
        let mut max_speed_squared: f32 = 0.0;
        for ((velocity, position), previous) in self.velocities.iter_mut().zip(&self.positions).zip(&self.previous) {
            *velocity = (*position - *previous) / dt * keep;
            max_speed_squared = max_speed_squared.max(velocity.length_squared());
        }
        max_speed_squared.sqrt()
    }
}

#[cfg(test)]
mod tests {
    use glam::{Vec2, Vec3};

    use super::*;

    fn triangle() -> ClothMesh {
        ClothMesh {
            positions: vec![Vec3::ZERO, Vec3::X, Vec3::Z],
            uvs: vec![Vec2::ZERO; 3],
            indices: vec![0, 2, 1],
        }
    }

    #[test]
    fn mass_is_density_times_area_split_between_corners() {
        let particles = Particles::from_mesh(&triangle(), 0.3);
        // Area 0.5 → each corner holds 0.5 / 3 m² × 0.3 kg/m² = 0.05 kg.
        assert!(particles.inverse_masses.iter().all(|&w| (w - 20.0).abs() < 1e-3));
    }

    #[test]
    fn prediction_skips_pinned_particles() {
        let mut particles = Particles::from_mesh(&triangle(), 1.0);
        particles.inverse_masses[0] = 0.0;
        particles.predict(Vec3A::new(0.0, -10.0, 0.0), 0.1);

        assert_eq!(particles.positions[0], Vec3A::ZERO);
        assert!((particles.positions[1].y - -0.1).abs() < 1e-6);
        assert_eq!(particles.previous[1], Vec3A::X);
    }

    #[test]
    fn velocity_follows_the_position_change() {
        let mut particles = Particles::from_mesh(&triangle(), 1.0);
        particles.previous = particles.positions.clone();
        particles.positions[2] += Vec3A::new(0.0, 0.5, 0.0);

        let max_speed = particles.update_velocities(0.5, 0.0);
        assert_eq!(particles.velocities[2], Vec3A::new(0.0, 1.0, 0.0));
        assert_eq!(max_speed, 1.0);
    }

    #[test]
    fn reset_places_particles_at_rest() {
        let mut particles = Particles::from_mesh(&triangle(), 1.0);
        particles.predict(Vec3A::new(0.0, -10.0, 0.0), 0.1);
        let start = [Vec3A::ONE; 3];
        particles.reset_to(&start);

        assert_eq!(particles.positions, start);
        assert_eq!(particles.previous, start);
        assert!(particles.velocities.iter().all(|v| *v == Vec3A::ZERO));
    }

    #[test]
    fn damping_slows_particles_down() {
        let mut particles = Particles::from_mesh(&triangle(), 1.0);
        particles.positions[0] += Vec3A::X;
        let undamped = particles.clone().update_velocities(1.0, 0.0);
        let damped = particles.update_velocities(1.0, 0.5);
        assert!(damped < undamped);
    }
}

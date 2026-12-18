use drape_core::scene::MeshId;
use drape_render::Renderer;
use drape_sim::{ClothSimulation, FixedStep};

use super::ClothVertices;

/// Runs a cloth simulation in step with the display and keeps the GPU copy
/// of its mesh current.
#[derive(Debug)]
pub struct ClothPlayback {
    simulation: ClothSimulation,
    clock: FixedStep,
    mesh: MeshId,
    vertices: ClothVertices,
    needs_upload: bool,
}

impl ClothPlayback {
    /// `mesh` is the scene mesh whose first primitive draws `vertices`.
    pub fn new(simulation: ClothSimulation, vertices: ClothVertices, mesh: MeshId) -> Self {
        Self {
            simulation,
            clock: FixedStep::default(),
            mesh,
            vertices,
            needs_upload: false,
        }
    }

    /// Simulates `elapsed` seconds of wall time.
    /// Returns `true` while the cloth is still moving.
    pub fn advance(&mut self, elapsed: f32) -> bool {
        let steps = self.clock.advance(elapsed);
        for _ in 0..steps {
            self.simulation.step(self.clock.interval());
        }
        if steps > 0 {
            self.refresh_vertices();
        }
        !self.simulation.is_at_rest()
    }

    /// Sends the latest vertices to the GPU, if they changed.
    pub fn upload(&mut self, renderer: &mut Renderer) {
        if self.needs_upload {
            let uploaded = renderer.update_vertices(self.mesh, 0, self.vertices.vertices());
            debug_assert!(uploaded, "cloth mesh {:?} does not match the loaded scene", self.mesh);
            self.needs_upload = false;
        }
    }

    /// Drops the cloth again from its starting position.
    pub fn restart(&mut self) {
        self.simulation.reset();
        self.clock.reset();
        self.refresh_vertices();
    }

    fn refresh_vertices(&mut self) {
        self.vertices.update(self.simulation.positions());
        self.needs_upload = true;
    }
}

#[cfg(test)]
mod tests {
    use drape_core::geometry::Vertex;
    use drape_sim::FabricPreset;

    use super::*;
    use crate::simulation::{DemoGarment, DrapeDemo, DrapeScene};

    fn playback() -> ClothPlayback {
        let drape = DrapeScene::new(DrapeDemo::new(DemoGarment::Poncho, FabricPreset::Silk));
        ClothPlayback::new(drape.simulation, drape.vertices, DrapeScene::CLOTH_MESH)
    }

    fn vertices(playback: &ClothPlayback) -> Vec<Vertex> {
        playback.vertices.vertices().to_vec()
    }

    fn lowest(playback: &ClothPlayback) -> f32 {
        vertices(playback)
            .iter()
            .map(|v| v.position[1])
            .fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn advancing_moves_the_cloth_and_reports_motion() {
        let mut playback = playback();
        let start = lowest(&playback);
        assert!(playback.advance(0.1));
        assert!(lowest(&playback) < start);
        assert!(playback.needs_upload);
    }

    #[test]
    fn a_frame_shorter_than_one_step_changes_nothing() {
        let mut playback = playback();
        let before = vertices(&playback);
        playback.advance(0.001);
        assert_eq!(vertices(&playback), before);
        assert!(!playback.needs_upload);
    }

    #[test]
    fn restart_returns_to_the_start() {
        let mut playback = playback();
        let start = vertices(&playback);
        playback.advance(0.1);
        playback.restart();
        assert_eq!(vertices(&playback), start);
    }
}

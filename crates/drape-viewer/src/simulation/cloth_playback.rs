use drape_core::scene::MeshId;
use drape_render::Renderer;
use drape_sim::{ClothSimulation, FixedStep};

use super::backends::{ClothBackend, CpuCloth, GpuCloth};
use super::{ClothSolver, ClothVertices};

/// Runs a cloth simulation in step with the display and keeps the
/// renderer's copy of its mesh current.
#[derive(Debug)]
pub struct ClothPlayback {
    backend: ClothBackend,
    clock: FixedStep,
    /// The cloth changed shape since the renderer last got it.
    shape_changed: bool,
}

impl ClothPlayback {
    /// Runs `simulation` on `solver`, drawing into the first primitive of
    /// `mesh` in the renderer's loaded scene; `vertices` show the cloth's
    /// starting shape. Falls back to the CPU if the scene lacks the mesh.
    pub fn new(
        simulation: ClothSimulation,
        vertices: ClothVertices,
        mesh: MeshId,
        solver: ClothSolver,
        renderer: &Renderer,
    ) -> Self {
        let on_gpu = match solver {
            ClothSolver::Gpu => GpuCloth::new(renderer, mesh, &simulation, vertices.indices()),
            ClothSolver::Cpu => None,
        };
        let backend = match on_gpu {
            Some(cloth) => ClothBackend::Gpu(Box::new(cloth)),
            None => ClothBackend::Cpu(Box::new(CpuCloth::new(simulation, vertices, mesh))),
        };
        Self::with_backend(backend)
    }

    fn with_backend(backend: ClothBackend) -> Self {
        Self {
            backend,
            clock: FixedStep::default(),
            shape_changed: false,
        }
    }

    /// The solver actually running the cloth.
    pub fn solver(&self) -> ClothSolver {
        match self.backend {
            ClothBackend::Cpu(_) => ClothSolver::Cpu,
            ClothBackend::Gpu(_) => ClothSolver::Gpu,
        }
    }

    /// Simulates `elapsed` seconds of wall time.
    /// Returns `true` while the cloth is still moving.
    pub fn advance(&mut self, elapsed: f32) -> bool {
        for _ in 0..self.clock.advance(elapsed) {
            self.backend.step(self.clock.interval());
            self.shape_changed = true;
        }
        !self.backend.is_at_rest()
    }

    /// Puts the latest shape into the renderer, if it changed.
    pub fn upload(&mut self, renderer: &mut Renderer) {
        if self.shape_changed {
            self.backend.upload(renderer);
            self.shape_changed = false;
        }
    }

    /// Drops the cloth again from its starting position.
    pub fn restart(&mut self) {
        self.backend.reset();
        self.clock.reset();
        self.shape_changed = true;
    }
}

#[cfg(test)]
mod tests {
    use drape_sim::FabricPreset;

    use super::*;
    use crate::simulation::{DemoGarment, DrapeDemo, DrapeScene};

    fn playback() -> ClothPlayback {
        let drape = DrapeScene::new(DrapeDemo::new(DemoGarment::Poncho, FabricPreset::Silk));
        let cloth = CpuCloth::new(drape.simulation, drape.vertices, DrapeScene::CLOTH_MESH);
        ClothPlayback::with_backend(ClothBackend::Cpu(Box::new(cloth)))
    }

    #[test]
    fn a_falling_cloth_is_moving() {
        let mut playback = playback();
        assert!(playback.advance(0.1));
        assert_eq!(playback.solver(), ClothSolver::Cpu);
    }

    #[test]
    fn the_shape_changes_only_when_a_step_runs() {
        let mut playback = playback();
        playback.advance(0.1 / 60.0);
        assert!(!playback.shape_changed, "less than a step has passed");
        playback.advance(1.0 / 60.0);
        assert!(playback.shape_changed);
    }

    #[test]
    fn restart_changes_the_shape() {
        let mut playback = playback();
        playback.restart();
        assert!(playback.shape_changed);
    }

    #[test]
    fn restart_rewinds_the_clock() {
        let mut playback = playback();
        // Leave part of a step on the clock; after a restart it must not
        // combine with the next frame into an extra step.
        playback.advance(1.5 / 60.0);
        playback.restart();
        assert_eq!(playback.clock.advance(0.5 / 60.0), 0);
    }
}

use drape_core::scene::MeshId;
use drape_render::Renderer;
use drape_sim::ClothSimulation;

use crate::simulation::ClothVertices;

/// Cloth simulated on the CPU; its vertices are rebuilt and uploaded.
#[derive(Debug)]
pub struct CpuCloth {
    simulation: ClothSimulation,
    vertices: ClothVertices,
    mesh: MeshId,
}

impl CpuCloth {
    /// `mesh` is the scene mesh whose first primitive draws `vertices`.
    pub fn new(simulation: ClothSimulation, vertices: ClothVertices, mesh: MeshId) -> Self {
        Self {
            simulation,
            vertices,
            mesh,
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.simulation.step(dt);
    }

    /// Rebuilds the vertices and sends them to the GPU.
    pub fn upload(&mut self, renderer: &mut Renderer) {
        self.vertices.update(self.simulation.positions());
        let uploaded = renderer.update_vertices(self.mesh, 0, self.vertices.vertices());
        debug_assert!(uploaded, "cloth mesh {:?} does not match the loaded scene", self.mesh);
    }

    pub fn reset(&mut self) {
        self.simulation.reset();
    }

    pub fn is_at_rest(&self) -> bool {
        self.simulation.is_at_rest()
    }
}

#[cfg(test)]
mod tests {
    use drape_sim::FabricPreset;

    use super::*;
    use crate::simulation::{DemoGarment, DrapeDemo, DrapeScene};

    fn cloth() -> CpuCloth {
        let drape = DrapeScene::new(DrapeDemo::new(DemoGarment::Poncho, FabricPreset::Silk));
        CpuCloth::new(drape.simulation, drape.vertices, DrapeScene::CLOTH_MESH)
    }

    fn lowest(cloth: &CpuCloth) -> f32 {
        cloth.simulation.positions().map(|p| p.y).fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn stepping_moves_the_cloth() {
        let mut cloth = cloth();
        let start = lowest(&cloth);
        for _ in 0..30 {
            cloth.step(1.0 / 60.0);
        }
        assert!(lowest(&cloth) < start);
    }

    #[test]
    fn reset_returns_to_the_start() {
        let mut cloth = cloth();
        let start: Vec<_> = cloth.simulation.positions().collect();
        cloth.step(1.0 / 60.0);
        cloth.reset();
        assert!(cloth.simulation.positions().eq(start));
    }
}

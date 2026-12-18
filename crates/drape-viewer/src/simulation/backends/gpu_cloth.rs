use std::mem::{offset_of, size_of};

use drape_core::geometry::Vertex;
use drape_core::scene::MeshId;
use drape_render::Renderer;
use drape_sim::ClothSimulation;
use drape_sim_gpu::{GpuClothSimulation, VertexLayout, VertexTarget};

/// [`Vertex`] in 4-byte words, as the compute solver addresses it.
const VERTEX_LAYOUT: VertexLayout = VertexLayout {
    stride: words(size_of::<Vertex>()),
    position_offset: words(offset_of!(Vertex, position)),
    normal_offset: words(offset_of!(Vertex, normal)),
};

const fn words(bytes: usize) -> u32 {
    (bytes / size_of::<f32>()) as u32
}

/// Cloth simulated by compute shaders that write the draped surface
/// straight into the renderer's vertex buffer.
#[derive(Debug)]
pub struct GpuCloth {
    simulation: GpuClothSimulation,
}

impl GpuCloth {
    /// Moves `simulation` onto the renderer's device, drawing into the first
    /// primitive of `mesh`. `None` if the loaded scene has no such mesh.
    pub fn new(renderer: &Renderer, mesh: MeshId, simulation: &ClothSimulation, indices: &[u32]) -> Option<Self> {
        let slot = renderer.vertex_slot(mesh, 0)?;
        let (device, queue) = renderer.device_and_queue();
        let target = VertexTarget {
            buffer: slot.buffer,
            first_vertex: slot.first_vertex,
            layout: VERTEX_LAYOUT,
            indices,
        };
        Some(Self {
            simulation: GpuClothSimulation::new(device, queue, simulation, target),
        })
    }

    pub fn step(&mut self, dt: f32) {
        self.simulation.step(dt);
    }

    /// Writes the vertices on the GPU; nothing passes through the CPU.
    pub fn upload(&self) {
        self.simulation.write_vertices();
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
    use super::*;

    #[test]
    fn layout_matches_the_vertex_struct() {
        assert_eq!(
            VERTEX_LAYOUT,
            VertexLayout {
                stride: 8,
                position_offset: 0,
                normal_offset: 3
            }
        );
    }
}

//! The two places a cloth can be simulated, behind one interface.

mod cpu_cloth;
mod gpu_cloth;

use drape_render::Renderer;

pub use cpu_cloth::CpuCloth;
pub use gpu_cloth::GpuCloth;

/// A cloth simulation on either solver. Both carry their whole state
/// inline and differ in size, so both are boxed.
#[derive(Debug)]
pub enum ClothBackend {
    Cpu(Box<CpuCloth>),
    Gpu(Box<GpuCloth>),
}

impl ClothBackend {
    pub fn step(&mut self, dt: f32) {
        match self {
            Self::Cpu(cloth) => cloth.step(dt),
            Self::Gpu(cloth) => cloth.step(dt),
        }
    }

    /// Puts the latest shape into the renderer's vertex buffer.
    pub fn upload(&mut self, renderer: &mut Renderer) {
        match self {
            Self::Cpu(cloth) => cloth.upload(renderer),
            Self::Gpu(cloth) => cloth.upload(),
        }
    }

    pub fn reset(&mut self) {
        match self {
            Self::Cpu(cloth) => cloth.reset(),
            Self::Gpu(cloth) => cloth.reset(),
        }
    }

    pub fn is_at_rest(&self) -> bool {
        match self {
            Self::Cpu(cloth) => cloth.is_at_rest(),
            Self::Gpu(cloth) => cloth.is_at_rest(),
        }
    }
}

//! wgpu renderer specialised for garments.
//!
//! The renderer runs unchanged on native (Vulkan, DX12, Metal) and on the web
//! (WebGPU). Its design favours predictable frame times:
//!
//! - one merged vertex/index buffer per scene, bound once per frame;
//! - bind groups split by update frequency (frame → material → object);
//! - a reusable, state-sorted draw list (no per-frame allocation);
//! - GPU-generated, gamma-correct mipmaps;
//! - reverse-Z depth and multisampling for crisp seams and stitch lines.

mod error;
mod gpu;
mod lighting;
mod pipeline;
mod renderer;
mod resources;
mod scene;
mod settings;
mod shaders;
mod uniforms;

pub use error::RenderError;
pub use lighting::{DirectionalLight, StudioLighting};
pub use renderer::Renderer;
pub use resources::VertexSlot;
pub use settings::RenderSettings;
/// Re-exported so callers can create a renderer without depending on wgpu.
pub use wgpu::SurfaceTarget;

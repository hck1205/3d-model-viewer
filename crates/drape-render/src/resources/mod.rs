//! GPU-resident copies of scene data.

mod geometry;
mod materials;
mod objects;
mod sampler;
mod texture;

pub use geometry::{PrimitiveRange, SceneGeometry};
pub use materials::{GpuMaterial, MaterialFactory};
pub use objects::ObjectBuffer;
pub use sampler::create_material_sampler;
pub use texture::{FallbackTextures, TextureUploader};

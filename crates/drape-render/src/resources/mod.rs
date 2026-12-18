//! GPU-resident copies of scene data and the shared objects they use.

mod geometry;
mod materials;
mod objects;
mod sampler;
mod shared;
mod texture;

pub use geometry::{PrimitiveRange, SceneGeometry, VertexSlot};
pub use materials::GpuMaterial;
pub use objects::ObjectBuffer;
use sampler::create_material_sampler;
pub use shared::SharedResources;
pub use texture::{FallbackTextures, TextureUploader};

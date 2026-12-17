//! Physically based fabric materials and their textures.

mod alpha;
mod channel;
mod fabric;
mod pbr;
mod texture;
mod uv_transform;

pub use alpha::AlphaMode;
pub use channel::TextureChannel;
pub use fabric::Sheen;
pub use pbr::{Material, MaterialTextures};
pub use texture::{ColorSpace, Texture, TextureId, TextureSlot};
pub use uv_transform::UvTransform;

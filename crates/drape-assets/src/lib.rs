//! Importers that turn interchange formats into a [`drape_core::scene::Scene`].
//!
//! glTF 2.0 is the primary format: every major garment CAD tool exports it,
//! and it natively carries PBR materials, sheen and material variants
//! (which map one-to-one onto colorways).

mod error;
mod gltf_import;
mod pixels;

pub use error::AssetError;
pub use gltf_import::{load_gltf, load_gltf_from_bytes};

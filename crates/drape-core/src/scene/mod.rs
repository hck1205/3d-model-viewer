//! The complete, renderable description of a garment and its colorways.

mod colorway;
mod description;
mod ids;
mod instance;

pub use colorway::{ColorwayId, MaterialBinding};
pub use description::Scene;
pub use ids::{MaterialId, MeshId};
pub use instance::Instance;

//! Triangle geometry and spatial bounds.

mod bounds;
mod mesh;
mod normals;
mod vertex;

pub use bounds::Aabb;
pub use mesh::{Mesh, Primitive};
pub use normals::{compute_smooth_normals, compute_smooth_normals_into};
pub use vertex::Vertex;

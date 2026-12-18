//! 2D sewing patterns and their conversion into simulation meshes.

mod delaunay;
mod outline;
mod pattern_mesh;

pub use outline::Pattern;
pub use pattern_mesh::{PatternMesh, mesh_pattern, segments_for};

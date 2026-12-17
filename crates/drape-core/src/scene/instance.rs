use glam::Mat4;

use super::MeshId;

/// A mesh placed in the world. Hierarchies are flattened at import time,
/// so the renderer never walks a node tree per frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Instance {
    pub mesh: MeshId,
    pub world_transform: Mat4,
}

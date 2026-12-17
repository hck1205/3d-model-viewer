use bytemuck::{Pod, Zeroable};
use glam::Mat4;

/// Per-instance transform, addressed with a dynamic offset (group 2).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct ObjectUniforms {
    model: [[f32; 4]; 4],
    /// Inverse-transpose of `model`, keeps normals perpendicular under
    /// non-uniform scale.
    normal_matrix: [[f32; 4]; 4],
}

impl ObjectUniforms {
    pub fn new(world_transform: &Mat4) -> Self {
        Self {
            model: world_transform.to_cols_array_2d(),
            normal_matrix: world_transform.inverse().transpose().to_cols_array_2d(),
        }
    }
}

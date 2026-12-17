use bytemuck::{Pod, Zeroable};

/// Interleaved vertex layout shared by every importer and the renderer.
///
/// Interleaving keeps all attributes of one vertex in a single cache line
/// (32 bytes), which is the fastest layout for vertex fetch on modern GPUs.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

impl Vertex {
    pub const SIZE_IN_BYTES: usize = size_of::<Self>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertex_is_tightly_packed_to_32_bytes() {
        assert_eq!(Vertex::SIZE_IN_BYTES, 32);
    }

    #[test]
    fn attribute_offsets_match_the_shader_vertex_layout() {
        assert_eq!(std::mem::offset_of!(Vertex, position), 0);
        assert_eq!(std::mem::offset_of!(Vertex, normal), 12);
        assert_eq!(std::mem::offset_of!(Vertex, uv), 24);
    }
}

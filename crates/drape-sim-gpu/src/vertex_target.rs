/// Where the solver writes the cloth's render vertices: straight into a
/// renderer's vertex buffer, so they never pass through the CPU.
#[derive(Debug, Clone, Copy)]
pub struct VertexTarget<'a> {
    /// A buffer created with `STORAGE` usage.
    pub buffer: &'a wgpu::Buffer,
    /// Index of the cloth's first vertex in `buffer`; vertex `i` is particle `i`.
    pub first_vertex: u32,
    pub layout: VertexLayout,
    /// The cloth's triangles, indexing particles; normals come from them.
    pub indices: &'a [u32],
}

/// How a vertex is laid out, in 4-byte words. Attributes other than
/// position and normal (such as UVs) are left untouched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VertexLayout {
    pub stride: u32,
    pub position_offset: u32,
    pub normal_offset: u32,
}

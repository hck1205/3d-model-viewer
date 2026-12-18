use drape_core::geometry::{Mesh, Vertex};
use wgpu::util::DeviceExt;

/// Where one primitive lives inside the merged scene buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimitiveRange {
    pub first_index: u32,
    pub index_count: u32,
    pub base_vertex: i32,
}

/// The vertices of one primitive inside the scene's vertex buffer, which
/// holds tightly packed [`Vertex`] values and allows storage access.
#[derive(Debug, Clone, Copy)]
pub struct VertexSlot<'a> {
    pub buffer: &'a wgpu::Buffer,
    pub first_vertex: u32,
    pub vertex_count: u32,
}

/// All scene geometry packed into a single vertex and a single index buffer,
/// so buffers are bound once per frame rather than once per draw.
#[derive(Debug)]
pub struct SceneGeometry {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    /// `ranges[mesh][primitive]`
    pub ranges: Vec<Vec<PrimitiveRange>>,
    /// `vertex_counts[mesh][primitive]`, to validate in-place updates.
    vertex_counts: Vec<Vec<u32>>,
}

impl SceneGeometry {
    pub fn new(device: &wgpu::Device, meshes: &[Mesh]) -> Self {
        let packed = pack(meshes);
        let create = |label, contents, usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        Self {
            vertex_buffer: create(
                "scene vertices",
                bytemuck::cast_slice(&packed.vertices),
                // Simulated cloth rewrites its vertices in place: from the CPU
                // (COPY_DST) or from a compute shader (STORAGE).
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::STORAGE,
            ),
            index_buffer: create(
                "scene indices",
                bytemuck::cast_slice(&packed.indices),
                wgpu::BufferUsages::INDEX,
            ),
            ranges: packed.ranges,
            vertex_counts: vertex_counts(meshes),
        }
    }

    /// Overwrites the vertices of one primitive. Topology is unchanged, so
    /// only the vertex bytes are uploaded: no buffer is recreated.
    /// Returns `false` (and writes nothing) if the primitive does not exist
    /// or `vertices` has a different length.
    pub fn write_vertices(&self, queue: &wgpu::Queue, mesh: usize, primitive: usize, vertices: &[Vertex]) -> bool {
        let Some(range) = self.ranges.get(mesh).and_then(|ranges| ranges.get(primitive)) else {
            return false;
        };
        if self.vertex_counts[mesh][primitive] as usize != vertices.len() {
            return false;
        }
        let offset = range.base_vertex as u64 * Vertex::SIZE_IN_BYTES as u64;
        queue.write_buffer(&self.vertex_buffer, offset, bytemuck::cast_slice(vertices));
        true
    }

    /// Where the vertices of one primitive live, for a compute shader to
    /// write them; `None` if the primitive does not exist.
    pub fn vertex_slot(&self, mesh: usize, primitive: usize) -> Option<VertexSlot<'_>> {
        let range = self.ranges.get(mesh)?.get(primitive)?;
        Some(VertexSlot {
            buffer: &self.vertex_buffer,
            first_vertex: range.base_vertex as u32,
            vertex_count: self.vertex_counts[mesh][primitive],
        })
    }

    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
    }
}

fn vertex_counts(meshes: &[Mesh]) -> Vec<Vec<u32>> {
    meshes
        .iter()
        .map(|mesh| {
            mesh.primitives
                .iter()
                .map(|primitive| primitive.vertices.len() as u32)
                .collect()
        })
        .collect()
}

#[derive(Debug, Default)]
struct PackedGeometry {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    ranges: Vec<Vec<PrimitiveRange>>,
}

/// Concatenates every primitive; indices stay local and are rebased at draw
/// time through `base_vertex`, so no index rewriting is needed.
fn pack(meshes: &[Mesh]) -> PackedGeometry {
    let primitives = || meshes.iter().flat_map(|mesh| &mesh.primitives);
    let mut packed = PackedGeometry {
        vertices: Vec::with_capacity(primitives().map(|p| p.vertices.len()).sum()),
        indices: Vec::with_capacity(primitives().map(|p| p.indices.len()).sum()),
        ranges: Vec::with_capacity(meshes.len()),
    };

    for mesh in meshes {
        let mut mesh_ranges = Vec::with_capacity(mesh.primitives.len());
        for primitive in &mesh.primitives {
            mesh_ranges.push(PrimitiveRange {
                first_index: packed.indices.len() as u32,
                index_count: primitive.indices.len() as u32,
                base_vertex: packed.vertices.len() as i32,
            });
            packed.vertices.extend_from_slice(&primitive.vertices);
            packed.indices.extend_from_slice(&primitive.indices);
        }
        packed.ranges.push(mesh_ranges);
    }
    packed
}

#[cfg(test)]
mod tests {
    use drape_core::geometry::{Aabb, Primitive};
    use drape_core::scene::{MaterialBinding, MaterialId};

    use super::*;

    fn triangle() -> Primitive {
        Primitive {
            vertices: vec![bytemuck::Zeroable::zeroed(); 3],
            indices: vec![0, 1, 2],
            material: MaterialBinding::single(MaterialId(0)),
            bounds: Aabb::EMPTY,
        }
    }

    #[test]
    fn ranges_are_grouped_per_mesh() {
        let mesh = |count| Mesh {
            name: None,
            primitives: vec![triangle(); count],
        };
        let packed = pack(&[mesh(1), mesh(2)]);
        assert_eq!(packed.ranges.iter().map(Vec::len).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(packed.ranges[1][1].base_vertex, 6);
    }

    #[test]
    fn second_primitive_is_offset_past_the_first() {
        let mesh = Mesh {
            name: None,
            primitives: vec![triangle(), triangle()],
        };
        let packed = pack(&[mesh]);

        assert_eq!(packed.vertices.len(), 6);
        assert_eq!(packed.indices, [0, 1, 2, 0, 1, 2]);
        assert_eq!(
            packed.ranges[0][1],
            PrimitiveRange {
                first_index: 3,
                index_count: 3,
                base_vertex: 3
            }
        );
    }
}

use drape_core::geometry::{Mesh, Vertex};
use wgpu::util::DeviceExt;

/// Where one primitive lives inside the merged scene buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimitiveRange {
    pub first_index: u32,
    pub index_count: u32,
    pub base_vertex: i32,
}

/// All scene geometry packed into a single vertex and a single index buffer,
/// so buffers are bound once per frame rather than once per draw.
#[derive(Debug)]
pub struct SceneGeometry {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    /// `ranges[mesh][primitive]`
    pub ranges: Vec<Vec<PrimitiveRange>>,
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
            vertex_buffer: create("scene vertices", bytemuck::cast_slice(&packed.vertices), wgpu::BufferUsages::VERTEX),
            index_buffer: create("scene indices", bytemuck::cast_slice(&packed.indices), wgpu::BufferUsages::INDEX),
            ranges: packed.ranges,
        }
    }

    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
    }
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

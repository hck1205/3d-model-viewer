use wgpu::util::DeviceExt;

use super::storage_buffer;
use crate::VertexTarget;
use crate::gpu_types::SurfaceParams;

/// What the surface kernel needs to write render vertices: the triangles,
/// the triangles around each vertex, and where the vertices go.
#[derive(Debug)]
pub struct SurfaceBuffers {
    pub params: wgpu::Buffer,
    pub indices: wgpu::Buffer,
    pub triangle_offsets: wgpu::Buffer,
    pub vertex_triangles: wgpu::Buffer,
    pub vertices: wgpu::Buffer,
}

impl SurfaceBuffers {
    pub fn new(device: &wgpu::Device, target: &VertexTarget<'_>, vertex_count: u32) -> Self {
        let (triangle_offsets, vertex_triangles) = triangles_around_vertices(target.indices, vertex_count as usize);
        let params = SurfaceParams {
            first_vertex: target.first_vertex,
            vertex_count,
            stride: target.layout.stride,
            position_offset: target.layout.position_offset,
            normal_offset: target.layout.normal_offset,
            _padding: [0; 3],
        };
        let none = wgpu::BufferUsages::empty();
        Self {
            params: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("cloth surface params"),
                contents: bytemuck::bytes_of(&params),
                usage: wgpu::BufferUsages::UNIFORM,
            }),
            indices: storage_buffer(device, "cloth indices", target.indices, none),
            triangle_offsets: storage_buffer(device, "cloth triangle offsets", &triangle_offsets, none),
            vertex_triangles: storage_buffer(device, "cloth vertex triangles", &vertex_triangles, none),
            vertices: target.buffer.clone(),
        }
    }
}

/// The triangles around each vertex, in compressed form: those of vertex `v`
/// are `triangles[offsets[v]..offsets[v + 1]]`.
fn triangles_around_vertices(indices: &[u32], vertex_count: usize) -> (Vec<u32>, Vec<u32>) {
    let (triangles, _) = indices.as_chunks::<3>();
    let mut offsets = vec![0u32; vertex_count + 1];
    for &corner in indices {
        offsets[corner as usize + 1] += 1;
    }
    for v in 0..vertex_count {
        offsets[v + 1] += offsets[v];
    }
    let mut next = offsets.clone();
    let mut around = vec![0u32; indices.len()];
    for (triangle, corners) in triangles.iter().enumerate() {
        for &corner in corners {
            let slot = &mut next[corner as usize];
            around[*slot as usize] = triangle as u32;
            *slot += 1;
        }
    }
    (offsets, around)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_vertex_lists_the_triangles_it_belongs_to() {
        // Two triangles sharing the edge 1-2; vertex 4 is unused.
        let (offsets, around) = triangles_around_vertices(&[0, 1, 2, 2, 1, 3], 5);
        assert_eq!(offsets, [0, 1, 3, 5, 6, 6]);
        let of = |v: usize| &around[offsets[v] as usize..offsets[v + 1] as usize];
        assert_eq!(of(0), [0]);
        assert_eq!(of(1), [0, 1]);
        assert_eq!(of(2), [0, 1]);
        assert_eq!(of(3), [1]);
        assert!(of(4).is_empty());
    }
}

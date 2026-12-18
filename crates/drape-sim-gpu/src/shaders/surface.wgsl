// Writes positions and smooth normals into the renderer's vertex buffer.
// Each vertex gathers the area-weighted normals of the triangles around it,
// so no two invocations write the same memory.

struct SurfaceTarget {
    first_vertex: u32,
    vertex_count: u32,
    // Vertex size and attribute offsets, in 4-byte words.
    stride: u32,
    position_offset: u32,
    normal_offset: u32,
    _padding0: u32,
    _padding1: u32,
    _padding2: u32,
}

@group(1) @binding(0) var<uniform> surface: SurfaceTarget;
@group(1) @binding(1) var<storage, read> indices: array<u32>;
// Triangles around vertex v: vertex_triangles[triangle_offsets[v] .. triangle_offsets[v + 1]].
@group(1) @binding(2) var<storage, read> triangle_offsets: array<u32>;
@group(1) @binding(3) var<storage, read> vertex_triangles: array<u32>;
@group(1) @binding(4) var<storage, read_write> vertices: array<f32>;

fn corner(triangle: u32, k: u32) -> vec3<f32> {
    return positions[indices[triangle * 3u + k]].xyz;
}

@compute @workgroup_size(WORKGROUP_SIZE)
fn write_surface(@builtin(global_invocation_id) id: vec3<u32>) {
    let v = id.x;
    if v >= surface.vertex_count {
        return;
    }
    var sum = vec3<f32>(0.0);
    for (var k = triangle_offsets[v]; k < triangle_offsets[v + 1u]; k++) {
        let triangle = vertex_triangles[k];
        let a = corner(triangle, 0u);
        sum += cross(corner(triangle, 1u) - a, corner(triangle, 2u) - a);
    }
    let length_squared = dot(sum, sum);
    var normal = vec3<f32>(0.0, 1.0, 0.0);
    if length_squared > 0.0 {
        normal = sum * inverseSqrt(length_squared);
    }

    let position = positions[v].xyz;
    let base = (surface.first_vertex + v) * surface.stride;
    for (var axis = 0u; axis < 3u; axis++) {
        vertices[base + surface.position_offset + axis] = position[axis];
        vertices[base + surface.normal_offset + axis] = normal[axis];
    }
}

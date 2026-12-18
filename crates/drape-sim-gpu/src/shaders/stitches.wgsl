// Seam stitches: each pair closes by at most `max_stitch_step` per substep.
@group(1) @binding(1) var<storage, read> pairs: array<vec2<u32>>;

@compute @workgroup_size(WORKGROUP_SIZE)
fn solve_stitches(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= batch.count {
        return;
    }
    let pair = pairs[batch.start + id.x];
    let a = positions[pair.x];
    let b = positions[pair.y];
    let total_weight = a.w + b.w;
    let gap = b.xyz - a.xyz;
    let length = length(gap);
    if total_weight == 0.0 || length <= EPSILON {
        return;
    }
    let closing = gap * (min(length, params.max_stitch_step) / (length * total_weight));
    positions[pair.x] = vec4<f32>(a.xyz + closing * a.w, a.w);
    positions[pair.y] = vec4<f32>(b.xyz - closing * b.w, b.w);
}

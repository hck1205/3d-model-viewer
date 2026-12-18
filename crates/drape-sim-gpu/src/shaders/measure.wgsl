// Reductions read back by the CPU: how far particles moved since a snapshot
// and how wide the widest seam still is. Non-negative floats order like
// their bit patterns, so an atomic max on the bits finds the largest value.

@group(1) @binding(0) var<storage, read> snapshot: array<vec4<f32>>;
@group(1) @binding(1) var<storage, read> stitch_pairs: array<vec2<u32>>;
// [0]: largest displacement since the snapshot; [1]: widest seam gap.
@group(1) @binding(2) var<storage, read_write> results: array<atomic<u32>, 2>;

@compute @workgroup_size(WORKGROUP_SIZE)
fn measure_displacement(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i >= params.particle_count {
        return;
    }
    let moved = distance(positions[i].xyz, snapshot[i].xyz);
    atomicMax(&results[0], bitcast<u32>(moved));
}

@compute @workgroup_size(WORKGROUP_SIZE)
fn measure_seam_gap(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i >= params.stitch_count {
        return;
    }
    let pair = stitch_pairs[i];
    let gap = distance(positions[pair.x].xyz, positions[pair.y].xyz);
    atomicMax(&results[1], bitcast<u32>(gap));
}

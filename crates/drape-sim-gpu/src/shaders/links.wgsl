// XPBD distance constraints (stretch and bending): one group per dispatch.
struct Link {
    a: u32,
    b: u32,
    rest_length: f32,
}

@group(1) @binding(1) var<storage, read> links: array<Link>;

@compute @workgroup_size(WORKGROUP_SIZE)
fn solve_links(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= batch.count {
        return;
    }
    let link = links[batch.start + id.x];
    let a = positions[link.a];
    let b = positions[link.b];
    let total_weight = a.w + b.w;
    if total_weight == 0.0 {
        return;
    }
    let delta = b.xyz - a.xyz;
    let length = length(delta);
    if length <= EPSILON {
        return;
    }
    let alpha = batch.compliance / (params.dt * params.dt);
    let correction = delta * (-(length - link.rest_length) / ((total_weight + alpha) * length));
    positions[link.a] = vec4<f32>(a.xyz - correction * a.w, a.w);
    positions[link.b] = vec4<f32>(b.xyz + correction * b.w, b.w);
}

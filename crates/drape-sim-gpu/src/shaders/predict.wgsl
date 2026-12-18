// Explicit prediction: free particles accelerate and move.
@compute @workgroup_size(WORKGROUP_SIZE)
fn predict(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i >= params.particle_count {
        return;
    }
    let particle = positions[i];
    previous[i] = particle;
    if particle.w > 0.0 {
        let velocity = velocities[i].xyz + params.gravity * params.dt;
        velocities[i] = vec4<f32>(velocity, 0.0);
        positions[i] = vec4<f32>(particle.xyz + velocity * params.dt, particle.w);
    }
}

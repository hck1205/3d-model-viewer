// Declarations shared by every kernel: per-step parameters and particle
// state (bind group 0). Kernel files add their own bind group 1.

const WORKGROUP_SIZE: u32 = 64u;
const EPSILON: f32 = 1.1920929e-7;

struct StepParams {
    gravity: vec3<f32>,
    // Substep length, in seconds.
    dt: f32,
    // Velocity kept per substep after damping.
    keep_velocity: f32,
    thickness: f32,
    friction: f32,
    max_stitch_step: f32,
    particle_count: u32,
    collider_count: u32,
    stitch_count: u32,
    _padding: u32,
}

@group(0) @binding(0) var<uniform> params: StepParams;
// xyz: position; w: inverse mass (zero for pinned particles).
@group(0) @binding(1) var<storage, read_write> positions: array<vec4<f32>>;
// Positions at the start of the substep.
@group(0) @binding(2) var<storage, read_write> previous: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> velocities: array<vec4<f32>>;

// End of a substep: push particles out of the body, apply friction, and
// derive velocities from the corrected positions.

const SPHERE: u32 = 0u;
const CAPSULE: u32 = 1u;

// Sphere:  a = (center, radius),  b.w = SPHERE
// Capsule: a = (start, radius),   b = (end, CAPSULE)
// Plane:   a = (normal, offset),  b.w = PLANE (anything else)
struct Collider {
    a: vec4<f32>,
    b: vec4<f32>,
}

struct Surface {
    distance: f32,
    normal: vec3<f32>,
}

@group(1) @binding(0) var<storage, read> colliders: array<Collider>;

fn closest_on_segment(point: vec3<f32>, start: vec3<f32>, end: vec3<f32>) -> vec3<f32> {
    let axis = end - start;
    let length_squared = dot(axis, axis);
    if length_squared <= EPSILON {
        return start;
    }
    return start + axis * clamp(dot(point - start, axis) / length_squared, 0.0, 1.0);
}

fn around_point(point: vec3<f32>, core: vec3<f32>, radius: f32) -> Surface {
    let offset = point - core;
    let length = length(offset);
    var normal = vec3<f32>(0.0, 1.0, 0.0);
    if length > EPSILON {
        normal = offset / length;
    }
    return Surface(length - radius, normal);
}

// Distance reported for colliders out of reach: the largest finite f32
// (WGSL rejects infinite constants).
const OUT_OF_REACH: f32 = 3.4e38;

// The surface of `collider` as seen from `point`; `distance` is
// OUT_OF_REACH when the point is farther than `margin` from it.
fn surface_within(collider: Collider, point: vec3<f32>, margin: f32) -> Surface {
    let kind = u32(collider.b.w);
    let far = Surface(OUT_OF_REACH, vec3<f32>(0.0));
    if kind == SPHERE || kind == CAPSULE {
        var core = collider.a.xyz;
        if kind == CAPSULE {
            core = closest_on_segment(point, collider.a.xyz, collider.b.xyz);
        }
        let reach = collider.a.w + margin;
        let offset = point - core;
        if dot(offset, offset) >= reach * reach {
            return far;
        }
        return around_point(point, core, collider.a.w);
    }
    let distance = dot(collider.a.xyz, point) - collider.a.w;
    if distance >= margin {
        return far;
    }
    return Surface(distance, collider.a.xyz);
}

@compute @workgroup_size(WORKGROUP_SIZE)
fn resolve_contacts(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i >= params.particle_count {
        return;
    }
    let particle = positions[i];
    let start = previous[i].xyz;
    var position = particle.xyz;
    if particle.w > 0.0 {
        var touched = false;
        var deepest_depth = 0.0;
        var deepest_normal = vec3<f32>(0.0);
        for (var c = 0u; c < params.collider_count; c++) {
            let surface = surface_within(colliders[c], position, params.thickness);
            if surface.distance < params.thickness {
                let depth = params.thickness - surface.distance;
                position += surface.normal * depth;
                if !touched || depth > deepest_depth {
                    deepest_depth = depth;
                    deepest_normal = surface.normal;
                }
                touched = true;
            }
        }
        if touched {
            // Positional Coulomb friction against this substep's sliding.
            let motion = position - start;
            let sliding = motion - deepest_normal * dot(motion, deepest_normal);
            let sliding_length = length(sliding);
            let grip = params.friction * deepest_depth;
            if sliding_length <= grip {
                position -= sliding;
            } else {
                position -= sliding * (grip / sliding_length);
            }
        }
    }
    positions[i] = vec4<f32>(position, particle.w);
    velocities[i] = vec4<f32>((position - start) / params.dt * params.keep_velocity, 0.0);
}

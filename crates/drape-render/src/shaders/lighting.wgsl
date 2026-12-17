// Light transport for a single shading point.

struct SurfaceSample {
    diffuse_color: vec3f,
    f0: vec3f,
    roughness: f32,
    alpha: f32, // roughness squared
    normal: vec3f,
    view: vec3f,
    n_dot_v: f32,
    sheen_color: vec3f,
    sheen_roughness: f32,
    occlusion: f32,
}

fn max_component(value: vec3f) -> f32 {
    return max(value.x, max(value.y, value.z));
}

// Energy reflected by the sheen layer is no longer available to the base
// layer; without this, fabrics with sheen look over-exposed.
fn sheen_albedo_scaling(surface: SurfaceSample) -> f32 {
    return 1.0 - 0.157 * max_component(surface.sheen_color);
}

fn shade_directional(surface: SurfaceSample, light: DirectionalLight) -> vec3f {
    let to_light = light.direction.xyz;
    let n_dot_l = dot(surface.normal, to_light);
    if n_dot_l <= 0.0 {
        return vec3f(0.0);
    }
    let half_vector = normalize(to_light + surface.view);
    let n_dot_h = saturate(dot(surface.normal, half_vector));
    let v_dot_h = saturate(dot(surface.view, half_vector));

    let fresnel = fresnel_schlick(surface.f0, v_dot_h);
    let specular = fresnel
        * distribution_ggx(n_dot_h, surface.alpha)
        * visibility_smith_ggx(surface.n_dot_v, n_dot_l, surface.alpha);
    let diffuse = (vec3f(1.0) - fresnel) * surface.diffuse_color / PI;
    let sheen = surface.sheen_color
        * distribution_charlie(n_dot_h, surface.sheen_roughness)
        * visibility_neubelt(surface.n_dot_v, n_dot_l);

    let base = (diffuse + specular) * sheen_albedo_scaling(surface);
    return (base + sheen) * light.radiance.rgb * n_dot_l;
}

fn hemisphere_radiance(direction: vec3f) -> vec3f {
    let up_amount = direction.y * 0.5 + 0.5;
    return mix(frame.ground_radiance.rgb, frame.sky_radiance.rgb, up_amount);
}

// Ambient studio light approximated by a sky/ground hemisphere.
fn shade_ambient(surface: SurfaceSample) -> vec3f {
    let fresnel = fresnel_schlick_roughness(surface.f0, surface.n_dot_v, surface.roughness);
    let irradiance = hemisphere_radiance(surface.normal);
    let diffuse = (vec3f(1.0) - fresnel) * surface.diffuse_color * irradiance;

    // Smooth surfaces reflect the mirror direction, rough ones the average sky.
    let mirror = reflect(-surface.view, surface.normal);
    let lobe_direction = normalize(mix(mirror, surface.normal, surface.alpha));
    let specular = fresnel * hemisphere_radiance(lobe_direction);

    let grazing = 1.0 - surface.n_dot_v;
    let sheen = surface.sheen_color * irradiance * grazing * grazing;

    let base = (diffuse + specular) * sheen_albedo_scaling(surface);
    return (base + sheen) * surface.occlusion;
}

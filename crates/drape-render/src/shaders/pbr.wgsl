// Physically based fabric shading: entry points.

struct VertexInput {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4f,
    @location(0) world_position: vec3f,
    @location(1) world_normal: vec3f,
    @location(2) uv: vec2f,
}

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    let world_position = object.model * vec4f(input.position, 1.0);

    var output: VertexOutput;
    output.clip_position = frame.view_projection * world_position;
    output.world_position = world_position.xyz;
    output.world_normal = (object.normal_matrix * vec4f(input.normal, 0.0)).xyz;
    output.uv = input.uv;
    return output;
}

struct MaterialSample {
    normal_uv: vec2f, // needed again to build the normal map's tangent frame
    base_color: vec4f,
    metallic_roughness: vec2f,
    tangent_space_normal: vec3f,
    occlusion: f32,
    emissive: vec3f,
}

fn transformed_uv(slot: u32, uv: vec2f) -> vec2f {
    let transform = material.uv_transforms[slot];
    let homogeneous = vec3f(uv, 1.0);
    return vec2f(dot(transform.row0.xyz, homogeneous), dot(transform.row1.xyz, homogeneous));
}

// All textures are sampled up front, in uniform control flow, as WGSL requires.
fn sample_material(uv: vec2f) -> MaterialSample {
    var result: MaterialSample;
    let base_color = textureSample(base_color_map, material_sampler, transformed_uv(BASE_COLOR_SLOT, uv));
    result.base_color = material.base_color * base_color;

    // glTF packs roughness in green and metalness in blue.
    let packed = textureSample(metallic_roughness_map, material_sampler, transformed_uv(METALLIC_ROUGHNESS_SLOT, uv));
    result.metallic_roughness = vec2f(material.metallic * packed.b, material.roughness * packed.g);

    result.normal_uv = transformed_uv(NORMAL_SLOT, uv);
    let encoded_normal = textureSample(normal_map, material_sampler, result.normal_uv).xyz * 2.0 - 1.0;
    result.tangent_space_normal = encoded_normal * vec3f(material.normal_scale, material.normal_scale, 1.0);

    let occlusion = textureSample(occlusion_map, material_sampler, transformed_uv(OCCLUSION_SLOT, uv)).r;
    result.occlusion = mix(1.0, occlusion, material.occlusion_strength);

    let emissive = textureSample(emissive_map, material_sampler, transformed_uv(EMISSIVE_SLOT, uv)).rgb;
    result.emissive = material.emissive.rgb * emissive;
    return result;
}

// Cloth is a zero-thickness surface: back faces (garment insides, lining)
// are shaded with the flipped normal instead of appearing black.
fn facing_normal(world_normal: vec3f, front_facing: bool) -> vec3f {
    let normal = normalize(world_normal);
    return select(-normal, normal, front_facing);
}

fn build_surface(input: VertexOutput, front_facing: bool, sample: MaterialSample) -> SurfaceSample {
    let geometric_normal = facing_normal(input.world_normal, front_facing);
    let mapped_normal = perturb_normal(geometric_normal, input.world_position, sample.normal_uv, sample.tangent_space_normal);
    let metallic = saturate(sample.metallic_roughness.x);
    let roughness = clamp(sample.metallic_roughness.y, 0.045, 1.0);

    var surface: SurfaceSample;
    surface.normal = select(geometric_normal, mapped_normal, material.has_normal_map != 0u);
    surface.view = normalize(frame.eye_position.xyz - input.world_position);
    surface.n_dot_v = max(dot(surface.normal, surface.view), 1e-4);
    surface.diffuse_color = sample.base_color.rgb * (1.0 - metallic);
    surface.f0 = mix(vec3f(0.04), sample.base_color.rgb, metallic);
    surface.roughness = roughness;
    surface.alpha = roughness * roughness;
    surface.sheen_color = material.sheen.rgb;
    surface.sheen_roughness = material.sheen.a;
    surface.occlusion = sample.occlusion;
    return surface;
}

@fragment
fn fs_main(input: VertexOutput, @builtin(front_facing) front_facing: bool) -> @location(0) vec4f {
    let sample = sample_material(input.uv);
    if sample.base_color.a < material.alpha_cutoff {
        discard;
    }
    let surface = build_surface(input, front_facing, sample);

    var radiance = shade_ambient(surface) + sample.emissive;
    let light_count = min(frame.light_count, MAX_LIGHTS);
    for (var index = 0u; index < light_count; index++) {
        radiance += shade_directional(surface, frame.lights[index]);
    }

    let display_color = tonemap_pbr_neutral(radiance * frame.exposure);
    return vec4f(display_color, sample.base_color.a);
}

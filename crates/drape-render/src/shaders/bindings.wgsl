// Resource bindings, grouped by update frequency:
//   group 0: once per frame    group 1: per material    group 2: per object

const MAX_LIGHTS: u32 = 4u;

struct DirectionalLight {
    direction: vec4f, // xyz: unit vector towards the light (world space)
    radiance: vec4f,  // rgb: colour * intensity
}

struct FrameUniforms {
    view_projection: mat4x4f,
    eye_position: vec4f,
    sky_radiance: vec4f,
    ground_radiance: vec4f,
    lights: array<DirectionalLight, MAX_LIGHTS>,
    exposure: f32,
    light_count: u32,
    _padding: vec2u,
}

// Texture channels, indexing MaterialUniforms.uv_transforms.
const BASE_COLOR_SLOT: u32 = 0u;
const METALLIC_ROUGHNESS_SLOT: u32 = 1u;
const NORMAL_SLOT: u32 = 2u;
const OCCLUSION_SLOT: u32 = 3u;
const EMISSIVE_SLOT: u32 = 4u;

// Affine UV matrix (KHR_texture_transform) as two rows; xyz are used.
struct UvTransform {
    row0: vec4f,
    row1: vec4f,
}

struct MaterialUniforms {
    base_color: vec4f,
    emissive: vec4f,
    sheen: vec4f, // rgb: colour, a: roughness
    metallic: f32,
    roughness: f32,
    normal_scale: f32,
    occlusion_strength: f32,
    alpha_cutoff: f32, // negative disables alpha testing
    has_normal_map: u32,
    _padding: vec2u,
    uv_transforms: array<UvTransform, 5>,
}

struct ObjectUniforms {
    model: mat4x4f,
    normal_matrix: mat4x4f,
}

@group(0) @binding(0) var<uniform> frame: FrameUniforms;

@group(1) @binding(0) var<uniform> material: MaterialUniforms;
@group(1) @binding(1) var base_color_map: texture_2d<f32>;
@group(1) @binding(2) var metallic_roughness_map: texture_2d<f32>;
@group(1) @binding(3) var normal_map: texture_2d<f32>;
@group(1) @binding(4) var occlusion_map: texture_2d<f32>;
@group(1) @binding(5) var emissive_map: texture_2d<f32>;
@group(1) @binding(6) var material_sampler: sampler;

@group(2) @binding(0) var<uniform> object: ObjectUniforms;

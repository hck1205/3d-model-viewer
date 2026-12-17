// Downsamples one mip level into the next with a bilinear 2x2 box filter.
// Rendering into an sRGB view makes the averaging happen in linear space.

struct FullscreenOutput {
    @builtin(position) clip_position: vec4f,
    @location(0) uv: vec2f,
}

// A single triangle covering the viewport; cheaper than a two-triangle quad.
@vertex
fn vs_fullscreen(@builtin(vertex_index) vertex_index: u32) -> FullscreenOutput {
    let uv = vec2f(f32((vertex_index << 1u) & 2u), f32(vertex_index & 2u));
    var output: FullscreenOutput;
    output.clip_position = vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    output.uv = uv;
    return output;
}

@group(0) @binding(0) var source_level: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;

@fragment
fn fs_downsample(input: FullscreenOutput) -> @location(0) vec4f {
    return textureSample(source_level, source_sampler, input.uv);
}

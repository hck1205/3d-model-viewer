// Khronos PBR Neutral tone mapper.
// Designed for e-commerce: base colours below the compression threshold are
// reproduced exactly, so a fabric swatch's sRGB value survives to the screen.
fn tonemap_pbr_neutral(color_in: vec3f) -> vec3f {
    let start_compression = 0.8 - 0.04;
    let desaturation = 0.15;

    let darkest = min(color_in.r, min(color_in.g, color_in.b));
    let offset = select(0.04, darkest - 6.25 * darkest * darkest, darkest < 0.08);
    var color = color_in - offset;

    let peak = max_component(color);
    if peak < start_compression {
        return color;
    }
    let headroom = 1.0 - start_compression;
    let new_peak = 1.0 - headroom * headroom / (peak + headroom - start_compression);
    color *= new_peak / peak;

    let blend = 1.0 - 1.0 / (desaturation * (peak - new_peak) + 1.0);
    return mix(color, vec3f(new_peak), blend);
}

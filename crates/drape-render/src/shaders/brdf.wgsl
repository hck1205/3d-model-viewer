// Microfacet BRDF terms.

const PI: f32 = 3.14159265359;

// GGX / Trowbridge-Reitz normal distribution.
fn distribution_ggx(n_dot_h: f32, alpha: f32) -> f32 {
    let alpha_squared = alpha * alpha;
    let denominator = n_dot_h * n_dot_h * (alpha_squared - 1.0) + 1.0;
    return alpha_squared / (PI * denominator * denominator);
}

// Height-correlated Smith visibility (Heitz 2014), includes the 1/(4 NdotL NdotV) factor.
fn visibility_smith_ggx(n_dot_v: f32, n_dot_l: f32, alpha: f32) -> f32 {
    let alpha_squared = alpha * alpha;
    let view_term = n_dot_l * sqrt(n_dot_v * n_dot_v * (1.0 - alpha_squared) + alpha_squared);
    let light_term = n_dot_v * sqrt(n_dot_l * n_dot_l * (1.0 - alpha_squared) + alpha_squared);
    return 0.5 / max(view_term + light_term, 1e-5);
}

fn fresnel_schlick(f0: vec3f, cos_theta: f32) -> vec3f {
    return f0 + (vec3f(1.0) - f0) * pow(1.0 - cos_theta, 5.0);
}

// Fresnel for pre-integrated environment light, damped by roughness.
fn fresnel_schlick_roughness(f0: vec3f, cos_theta: f32, roughness: f32) -> vec3f {
    return f0 + (max(vec3f(1.0 - roughness), f0) - f0) * pow(1.0 - cos_theta, 5.0);
}

// "Charlie" sheen distribution (Estevez & Kulla 2017): models fibres that
// scatter light towards grazing angles, the signature look of velvet and fleece.
fn distribution_charlie(n_dot_h: f32, sheen_roughness: f32) -> f32 {
    let alpha = max(sheen_roughness * sheen_roughness, 1e-3);
    let inverse_alpha = 1.0 / alpha;
    let sin_squared = max(1.0 - n_dot_h * n_dot_h, 0.0078125);
    return (2.0 + inverse_alpha) * pow(sin_squared, inverse_alpha * 0.5) / (2.0 * PI);
}

// Cloth visibility term (Neubelt & Pettineo 2013).
fn visibility_neubelt(n_dot_v: f32, n_dot_l: f32) -> f32 {
    return 1.0 / (4.0 * (n_dot_l + n_dot_v - n_dot_l * n_dot_v));
}

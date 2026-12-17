// Normal mapping without precomputed tangents (Schüler 2013, "Followup:
// Normal Mapping Without Precomputed Tangents"). The tangent frame is
// rebuilt from screen-space derivatives, which saves 16 bytes per vertex
// and works for exports that omit tangents.
fn perturb_normal(normal: vec3f, position: vec3f, uv: vec2f, tangent_space_normal: vec3f) -> vec3f {
    let dp_dx = dpdx(position);
    let dp_dy = dpdy(position);
    let duv_dx = dpdx(uv);
    let duv_dy = dpdy(uv);

    let dp_dy_perpendicular = cross(dp_dy, normal);
    let dp_dx_perpendicular = cross(normal, dp_dx);
    let tangent = dp_dy_perpendicular * duv_dx.x + dp_dx_perpendicular * duv_dy.x;
    let bitangent = dp_dy_perpendicular * duv_dx.y + dp_dx_perpendicular * duv_dy.y;

    let scale_squared = max(dot(tangent, tangent), dot(bitangent, bitangent));
    if scale_squared < 1e-20 {
        return normal; // degenerate UV mapping
    }
    let inverse_scale = inverseSqrt(scale_squared);
    let tangent_frame = mat3x3f(tangent * inverse_scale, bitangent * inverse_scale, normal);
    return normalize(tangent_frame * tangent_space_normal);
}

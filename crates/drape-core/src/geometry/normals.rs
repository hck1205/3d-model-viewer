use glam::Vec3;

/// Computes area-weighted smooth vertex normals for an indexed triangle list.
///
/// Garment exports occasionally omit normals; smooth normals are the right
/// fallback for cloth, which is a continuous surface without hard creases.
pub fn compute_smooth_normals(positions: &[Vec3], indices: &[u32]) -> Vec<Vec3> {
    let mut normals = vec![Vec3::ZERO; positions.len()];

    for triangle in indices.chunks_exact(3) {
        let [a, b, c] = [triangle[0], triangle[1], triangle[2]].map(|i| i as usize);
        // The un-normalised cross product is proportional to the triangle area,
        // which gives larger faces proportionally more influence.
        let face_normal = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        normals[a] += face_normal;
        normals[b] += face_normal;
        normals[c] += face_normal;
    }

    normals
        .into_iter()
        .map(|normal| normal.try_normalize().unwrap_or(Vec3::Y))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_clockwise_triangle_faces_positive_z() {
        let positions = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let normals = compute_smooth_normals(&positions, &[0, 1, 2]);
        assert!(normals.iter().all(|n| n.abs_diff_eq(Vec3::Z, 1e-6)));
    }

    #[test]
    fn unreferenced_vertex_gets_a_valid_fallback() {
        let positions = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::ONE];
        let normals = compute_smooth_normals(&positions, &[0, 1, 2]);
        assert_eq!(normals[3], Vec3::Y);
    }
}

use glam::Vec3;

/// Computes area-weighted smooth vertex normals for an indexed triangle list.
///
/// Garment exports occasionally omit normals; smooth normals are the right
/// fallback for cloth, which is a continuous surface without hard creases.
pub fn compute_smooth_normals(positions: &[Vec3], indices: &[u32]) -> Vec<Vec3> {
    let mut normals = Vec::new();
    compute_smooth_normals_into(positions, indices, &mut normals);
    normals
}

/// [`compute_smooth_normals`] into a reused buffer: no allocation once
/// `normals` has grown to size. Meant for deforming cloth, every frame.
pub fn compute_smooth_normals_into(positions: &[Vec3], indices: &[u32], normals: &mut Vec<Vec3>) {
    normals.clear();
    normals.resize(positions.len(), Vec3::ZERO);

    let (triangles, _) = indices.as_chunks::<3>();
    for triangle in triangles {
        let [a, b, c] = triangle.map(|i| i as usize);
        // The un-normalised cross product is proportional to the triangle area,
        // which gives larger faces proportionally more influence.
        let face_normal = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        normals[a] += face_normal;
        normals[b] += face_normal;
        normals[c] += face_normal;
    }

    for normal in normals.iter_mut() {
        *normal = normal.try_normalize().unwrap_or(Vec3::Y);
    }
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

    #[test]
    fn shared_vertex_averages_adjacent_faces() {
        // Two equal faces folded 90 degrees along the X axis share the edge 0-1,
        // traversed in opposite directions (consistent winding): +Z and -Y faces.
        let positions = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z];
        let normals = compute_smooth_normals(&positions, &[0, 1, 2, 1, 0, 3]);
        let expected = Vec3::new(0.0, -1.0, 1.0).normalize();
        assert!(normals[0].abs_diff_eq(expected, 1e-6));
    }

    #[test]
    fn larger_faces_weigh_more() {
        let positions = [Vec3::ZERO, Vec3::X * 10.0, Vec3::Y * 10.0, Vec3::NEG_Z];
        // A face 100x larger (normal +Z) and a small face (normal -Y) share vertex 0.
        let normals = compute_smooth_normals(&positions, &[0, 1, 2, 0, 3, 1]);
        assert!(normals[0].z > 0.99, "{:?}", normals[0]);
    }

    #[test]
    fn reused_buffer_is_resized_and_fully_overwritten() {
        let mut normals = vec![Vec3::NEG_X; 7];
        compute_smooth_normals_into(&[Vec3::ZERO, Vec3::X, Vec3::Y], &[0, 1, 2], &mut normals);
        assert_eq!(normals, [Vec3::Z; 3]);
    }

    #[test]
    fn degenerate_triangle_does_not_produce_nan() {
        let positions = [Vec3::ZERO, Vec3::ZERO, Vec3::ZERO];
        let normals = compute_smooth_normals(&positions, &[0, 1, 2]);
        assert!(normals.iter().all(|n| n.is_finite()));
    }
}

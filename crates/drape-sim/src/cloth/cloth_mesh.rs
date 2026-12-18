use glam::{Vec2, Vec3};

/// A piece of cloth: an indexed triangle list with two shapes.
///
/// - `positions` is where the cloth starts the simulation (e.g. pattern
///   pieces arranged around a body);
/// - `rest_positions` is its unstressed shape (e.g. the flat 2D pattern).
///   Stretch and bending resistance pull the cloth back towards it, and
///   particle masses come from its areas.
///
/// Triangles are counter-clockwise when seen from the outer side, so the
/// outer side is the front face for rendering.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClothMesh {
    pub positions: Vec<Vec3>,
    pub rest_positions: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub indices: Vec<u32>,
}

impl ClothMesh {
    /// A cloth that starts in its rest shape.
    pub fn at_rest(positions: Vec<Vec3>, uvs: Vec<Vec2>, indices: Vec<u32>) -> Self {
        Self {
            rest_positions: positions.clone(),
            positions,
            uvs,
            indices,
        }
    }

    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    pub fn triangles(&self) -> impl Iterator<Item = [usize; 3]> + '_ {
        let (triangles, _) = self.indices.as_chunks::<3>();
        triangles.iter().map(|triangle| triangle.map(|index| index as usize))
    }

    /// Each vertex's share of the rest surface: a third of every adjacent
    /// triangle's area. Multiplied by the areal density this is the mass.
    pub fn vertex_areas(&self) -> Vec<f32> {
        let mut areas = vec![0.0; self.vertex_count()];
        let rest = &self.rest_positions;
        for [a, b, c] in self.triangles() {
            let third_of_area = (rest[b] - rest[a]).cross(rest[c] - rest[a]).length() / 6.0;
            areas[a] += third_of_area;
            areas[b] += third_of_area;
            areas[c] += third_of_area;
        }
        areas
    }

    /// Appends `other`, renumbering its indices. Returns the index of its
    /// first vertex in the combined mesh.
    pub fn append(&mut self, other: &ClothMesh) -> u32 {
        let base = self.vertex_count() as u32;
        self.positions.extend_from_slice(&other.positions);
        self.rest_positions.extend_from_slice(&other.rest_positions);
        self.uvs.extend_from_slice(&other.uvs);
        self.indices.extend(other.indices.iter().map(|index| base + index));
        base
    }

    /// Drops vertices that no triangle references and renumbers the rest.
    pub(crate) fn remove_unreferenced_vertices(&mut self) {
        const UNUSED: u32 = u32::MAX;
        let mut remap = vec![UNUSED; self.vertex_count()];
        let mut next = 0;
        for index in &mut self.indices {
            let slot = &mut remap[*index as usize];
            if *slot == UNUSED {
                *slot = next;
                next += 1;
            }
            *index = *slot;
        }

        self.positions = compact(&self.positions, &remap, next);
        self.rest_positions = compact(&self.rest_positions, &remap, next);
        self.uvs = compact(&self.uvs, &remap, next);
    }
}

/// Moves each kept value to its new index; `remap[old] == u32::MAX` drops it.
fn compact<T: Copy + Default>(values: &[T], remap: &[u32], count: u32) -> Vec<T> {
    let mut compacted = vec![T::default(); count as usize];
    for (old, &new) in remap.iter().enumerate().filter(|(_, new)| **new != u32::MAX) {
        compacted[new as usize] = values[old];
    }
    compacted
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_triangles_and_a_stray_vertex() -> ClothMesh {
        ClothMesh::at_rest(
            vec![
                Vec3::ZERO,
                Vec3::new(9.0, 9.0, 9.0),
                Vec3::X,
                Vec3::Z,
                Vec3::new(1.0, 0.0, 1.0),
            ],
            vec![Vec2::ZERO, Vec2::splat(9.0), Vec2::X, Vec2::Y, Vec2::ONE],
            vec![0, 3, 2, 2, 3, 4],
        )
    }

    #[test]
    fn vertex_areas_sum_to_the_surface_area() {
        let areas = two_triangles_and_a_stray_vertex().vertex_areas();
        assert!((areas.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert_eq!(areas[1], 0.0);
    }

    #[test]
    fn areas_come_from_the_rest_shape_not_the_start_pose() {
        let mut mesh = two_triangles_and_a_stray_vertex();
        mesh.positions.iter_mut().for_each(|p| *p *= 3.0);
        assert!((mesh.vertex_areas().iter().sum::<f32>() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn removing_unreferenced_vertices_keeps_the_shape() {
        let mut mesh = two_triangles_and_a_stray_vertex();
        mesh.remove_unreferenced_vertices();

        assert_eq!(mesh.vertex_count(), 4);
        assert_eq!((mesh.uvs.len(), mesh.rest_positions.len()), (4, 4));
        let corners: Vec<Vec3> = mesh.indices.iter().map(|&i| mesh.positions[i as usize]).collect();
        assert_eq!(
            corners,
            [Vec3::ZERO, Vec3::Z, Vec3::X, Vec3::X, Vec3::Z, Vec3::new(1.0, 0.0, 1.0)]
        );
    }

    #[test]
    fn append_offsets_the_second_meshes_indices() {
        let mut mesh = two_triangles_and_a_stray_vertex();
        let base = mesh.append(&two_triangles_and_a_stray_vertex());
        assert_eq!(base, 5);
        assert_eq!(mesh.vertex_count(), 10);
        assert_eq!(&mesh.indices[6..], &[5, 8, 7, 7, 8, 9]);
    }
}

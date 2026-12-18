use glam::{Vec2, Vec3};

/// A piece of cloth in its rest shape: an indexed triangle list.
///
/// Triangles are counter-clockwise when seen from the outer side, so the
/// outer side is the front face for rendering.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClothMesh {
    pub positions: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub indices: Vec<u32>,
}

impl ClothMesh {
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    pub fn triangles(&self) -> impl Iterator<Item = [usize; 3]> + '_ {
        let (triangles, _) = self.indices.as_chunks::<3>();
        triangles.iter().map(|triangle| triangle.map(|index| index as usize))
    }

    /// Each vertex's share of the surface: a third of every adjacent
    /// triangle's area. Multiplied by the areal density this is the mass.
    pub fn vertex_areas(&self) -> Vec<f32> {
        let mut areas = vec![0.0; self.vertex_count()];
        for [a, b, c] in self.triangles() {
            let p = &self.positions;
            let third_of_area = (p[b] - p[a]).cross(p[c] - p[a]).length() / 6.0;
            areas[a] += third_of_area;
            areas[b] += third_of_area;
            areas[c] += third_of_area;
        }
        areas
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

        let mut positions = vec![Vec3::ZERO; next as usize];
        let mut uvs = vec![Vec2::ZERO; next as usize];
        for (old, &new) in remap.iter().enumerate().filter(|(_, new)| **new != UNUSED) {
            positions[new as usize] = self.positions[old];
            uvs[new as usize] = self.uvs[old];
        }
        self.positions = positions;
        self.uvs = uvs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_triangles_and_a_stray_vertex() -> ClothMesh {
        ClothMesh {
            positions: vec![Vec3::ZERO, Vec3::new(9.0, 9.0, 9.0), Vec3::X, Vec3::Z, Vec3::new(1.0, 0.0, 1.0)],
            uvs: vec![Vec2::ZERO, Vec2::splat(9.0), Vec2::X, Vec2::Y, Vec2::ONE],
            indices: vec![0, 3, 2, 2, 3, 4],
        }
    }

    #[test]
    fn vertex_areas_sum_to_the_surface_area() {
        let areas = two_triangles_and_a_stray_vertex().vertex_areas();
        assert!((areas.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert_eq!(areas[1], 0.0);
    }

    #[test]
    fn removing_unreferenced_vertices_keeps_the_shape() {
        let mut mesh = two_triangles_and_a_stray_vertex();
        mesh.remove_unreferenced_vertices();

        assert_eq!(mesh.vertex_count(), 4);
        assert_eq!(mesh.uvs.len(), 4);
        let corners: Vec<Vec3> = mesh.indices.iter().map(|&i| mesh.positions[i as usize]).collect();
        assert_eq!(corners, [Vec3::ZERO, Vec3::Z, Vec3::X, Vec3::X, Vec3::Z, Vec3::new(1.0, 0.0, 1.0)]);
    }
}

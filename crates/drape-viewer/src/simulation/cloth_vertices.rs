use drape_core::geometry::{Vertex, compute_smooth_normals_into};
use drape_sim::ClothMesh;
use glam::{Vec2, Vec3};

/// Turns particle positions into render vertices for a cloth of fixed
/// topology: smooth normals from the current shape, UVs from the rest shape.
///
/// Buffers are kept between calls, so a frame allocates nothing.
#[derive(Debug, Clone)]
pub struct ClothVertices {
    indices: Vec<u32>,
    uvs: Vec<Vec2>,
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    vertices: Vec<Vertex>,
}

impl ClothVertices {
    /// Starts out showing `cloth` in its rest shape.
    pub fn new(cloth: &ClothMesh) -> Self {
        let mut vertices = Self {
            indices: cloth.indices.clone(),
            uvs: cloth.uvs.clone(),
            positions: Vec::with_capacity(cloth.vertex_count()),
            normals: Vec::with_capacity(cloth.vertex_count()),
            vertices: Vec::with_capacity(cloth.vertex_count()),
        };
        vertices.update(cloth.positions.iter().copied());
        vertices
    }

    /// Rebuilds every vertex from new particle `positions`, in mesh order.
    pub fn update(&mut self, positions: impl Iterator<Item = Vec3>) {
        self.positions.clear();
        self.positions.extend(positions);
        compute_smooth_normals_into(&self.positions, &self.indices, &mut self.normals);

        self.vertices.clear();
        self.vertices
            .extend(
                self.positions
                    .iter()
                    .zip(&self.normals)
                    .zip(&self.uvs)
                    .map(|((position, normal), uv)| Vertex {
                        position: position.to_array(),
                        normal: normal.to_array(),
                        uv: uv.to_array(),
                    }),
            );
    }

    pub fn vertices(&self) -> &[Vertex] {
        &self.vertices
    }

    pub fn indices(&self) -> &[u32] {
        &self.indices
    }
}

#[cfg(test)]
mod tests {
    use drape_sim::Sheet;

    use super::*;

    fn sheet() -> ClothMesh {
        Sheet::square(1.0, 2).build(Vec3::ZERO)
    }

    #[test]
    fn rest_shape_is_flat_and_faces_up() {
        let cloth = ClothVertices::new(&sheet());
        assert_eq!(cloth.vertices().len(), 9);
        assert!(
            cloth
                .vertices()
                .iter()
                .all(|v| Vec3::from(v.normal).abs_diff_eq(Vec3::Y, 1e-6))
        );
    }

    #[test]
    fn update_moves_vertices_and_keeps_uvs() {
        let mesh = sheet();
        let mut cloth = ClothVertices::new(&mesh);
        cloth.update(mesh.positions.iter().map(|p| *p + Vec3::Y));

        assert!(cloth.vertices().iter().all(|v| v.position[1] == 1.0));
        assert!(
            cloth
                .vertices()
                .iter()
                .map(|v| v.uv)
                .eq(mesh.uvs.iter().map(|uv| uv.to_array()))
        );
    }

    #[test]
    fn normals_follow_the_new_shape() {
        let mesh = sheet();
        let mut cloth = ClothVertices::new(&mesh);
        // Mirror the sheet upside down: winding now faces down.
        cloth.update(mesh.positions.iter().map(|p| Vec3::new(p.x, p.y, -p.z)));
        assert!(cloth.vertices().iter().all(|v| v.normal[1] < 0.0));
    }
}

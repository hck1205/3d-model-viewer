use drape_core::geometry::{Aabb, Mesh, Primitive, Vertex};
use drape_core::scene::{Instance, MaterialBinding, MaterialId, MeshId, Scene};
use drape_sim::{
    Body, ClothSimulation, FabricPreset, SewnGarment, Sheet, SimulationSettings, SurfaceMesh, mannequin, sleeveless_top,
};
use glam::{Mat4, Vec3};

use super::fabric_look::{fabric_material, mannequin_material};
use super::{ClothVertices, DemoGarment, DrapeDemo};

/// A square poncho: 1.4 m across, with a neck opening that fits loosely
/// around the mannequin's neck (radius 0.055 m). A tight opening keeps
/// slippery fabric from sliding off one shoulder. 48 segments (about 2.4k
/// particles) keeps a 60 Hz step within a few milliseconds.
const PONCHO: Sheet = Sheet {
    width: 1.4,
    depth: 1.4,
    segments: 48,
    hole_radius: 0.08,
};
/// Where the poncho starts: around the neck, between the shoulders
/// (top at 1.50 m) and the chin (1.60 m), so it never has to pass the head.
const DROP_CENTER: Vec3 = Vec3::new(0.0, 1.56, 0.0);
/// Triangle size for sewn garments: about 2.5k particles for the top.
const PATTERN_SPACING: f32 = 0.025;
/// Segments around each body part's circumference.
const BODY_DETAIL: u32 = 24;

/// A body with cloth arranged around it, ready to sew and drape.
#[derive(Debug, Clone)]
pub struct DrapeScene {
    pub scene: Scene,
    pub simulation: ClothSimulation,
    pub vertices: ClothVertices,
}

impl DrapeScene {
    /// The mesh the cloth is drawn with; its vertices change every frame.
    pub const CLOTH_MESH: MeshId = MeshId(1);
    const BODY_MESH: MeshId = MeshId(0);
    const BODY_MATERIAL: MaterialId = MaterialId(0);
    const CLOTH_MATERIAL: MaterialId = MaterialId(1);

    /// The demo's garment around a mannequin, in the demo's fabric.
    pub fn new(demo: DrapeDemo) -> Self {
        let garment = match demo.garment {
            DemoGarment::Poncho => SewnGarment::seamless(PONCHO.build(DROP_CENTER)),
            DemoGarment::SleevelessTop => sleeveless_top().sew(PATTERN_SPACING),
        };
        Self::draped(&garment, demo.fabric)
    }

    fn draped(garment: &SewnGarment, fabric: FabricPreset) -> Self {
        let body = mannequin();
        let settings = SimulationSettings::default();
        let vertices = ClothVertices::new(&garment.cloth);
        Self {
            scene: Self::assemble(&body, &vertices, fabric),
            simulation: ClothSimulation::for_garment(garment, fabric.fabric(), body, settings),
            vertices,
        }
    }

    fn assemble(body: &Body, cloth: &ClothVertices, fabric: FabricPreset) -> Scene {
        let mut meshes = vec![Mesh::default(); 2];
        meshes[Self::BODY_MESH.index()] = single_primitive("mannequin", body_primitive(body, Self::BODY_MATERIAL));
        meshes[Self::CLOTH_MESH.index()] = single_primitive(
            "cloth",
            primitive(
                cloth.vertices().to_vec(),
                cloth.indices().to_vec(),
                Self::CLOTH_MATERIAL,
            ),
        );

        Scene {
            instances: [Self::BODY_MESH, Self::CLOTH_MESH]
                .map(|mesh| Instance {
                    mesh,
                    world_transform: Mat4::IDENTITY,
                })
                .to_vec(),
            meshes,
            // Indexed by BODY_MATERIAL and CLOTH_MATERIAL.
            materials: vec![mannequin_material(), fabric_material(fabric)],
            textures: Vec::new(),
            colorways: Vec::new(),
        }
    }
}

fn single_primitive(name: &str, primitive: Primitive) -> Mesh {
    Mesh {
        name: Some(name.to_owned()),
        primitives: vec![primitive],
    }
}

/// Every body part merged into one draw.
fn body_primitive(body: &Body, material: MaterialId) -> Primitive {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for part in body.surface_meshes(BODY_DETAIL) {
        let base = vertices.len() as u32;
        indices.extend(part.indices.iter().map(|index| base + index));
        vertices.extend(surface_vertices(&part));
    }
    primitive(vertices, indices, material)
}

fn surface_vertices(part: &SurfaceMesh) -> impl Iterator<Item = Vertex> + '_ {
    part.positions
        .iter()
        .zip(&part.normals)
        .map(|(position, normal)| Vertex {
            position: position.to_array(),
            normal: normal.to_array(),
            uv: [0.0; 2],
        })
}

fn primitive(vertices: Vec<Vertex>, indices: Vec<u32>, material: MaterialId) -> Primitive {
    Primitive {
        bounds: Aabb::from_points(vertices.iter().map(|vertex| Vec3::from_array(vertex.position))),
        vertices,
        indices,
        material: MaterialBinding::single(material),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poncho() -> DrapeScene {
        DrapeScene::new(DrapeDemo::new(DemoGarment::Poncho, FabricPreset::Cotton))
    }

    fn top() -> DrapeScene {
        DrapeScene::new(DrapeDemo::new(DemoGarment::SleevelessTop, FabricPreset::Cotton))
    }

    #[test]
    fn the_top_is_sewn_and_the_poncho_is_not() {
        assert!(top().simulation.is_sewing());
        assert!(!poncho().simulation.is_sewing());
    }

    #[test]
    fn scene_holds_the_body_and_the_cloth() {
        let drape = poncho();
        assert_eq!(drape.scene.meshes.len(), 2);
        assert_eq!(drape.scene.instances.len(), 2);
        assert_eq!(drape.scene.materials[1].name.as_deref(), Some("cotton"));
    }

    #[test]
    fn cloth_mesh_matches_the_simulated_particles() {
        let drape = poncho();
        let cloth = &drape.scene.meshes[DrapeScene::CLOTH_MESH.index()].primitives[0];
        assert_eq!(cloth.vertices.len(), drape.simulation.particle_count());
        assert_eq!(cloth.indices, drape.vertices.indices());
    }

    #[test]
    fn every_garment_starts_clear_of_the_body() {
        let body = mannequin();
        let thickness = SimulationSettings::default().thickness;
        for drape in [poncho(), top()] {
            for vertex in drape.vertices.vertices() {
                let mut point = glam::Vec3A::from_array(vertex.position);
                assert!(
                    body.push_out(&mut point, thickness).is_none(),
                    "{:?} starts inside the body",
                    vertex.position
                );
            }
        }
    }

    #[test]
    fn body_indices_stay_within_its_vertices() {
        let body = &poncho().scene.meshes[0].primitives[0];
        assert!(body.indices.iter().all(|&index| (index as usize) < body.vertices.len()));
        assert!(!body.indices.is_empty());
    }
}

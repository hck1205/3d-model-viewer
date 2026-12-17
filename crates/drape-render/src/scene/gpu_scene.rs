use drape_core::geometry::Mesh;
use drape_core::scene::{ColorwayId, MaterialBinding, Scene};
use glam::{Mat4, Vec3};

use crate::pipeline::BindGroupLayouts;
use crate::resources::{FallbackTextures, GpuMaterial, MaterialFactory, ObjectBuffer, PrimitiveRange, SceneGeometry, TextureUploader};

/// A primitive as the draw list sees it.
#[derive(Debug, Clone)]
pub struct GpuPrimitive {
    pub range: PrimitiveRange,
    pub material: MaterialBinding,
    pub local_center: Vec3,
}

/// A mesh placement with its slot in the object buffer.
#[derive(Debug, Clone, Copy)]
pub struct GpuInstance {
    pub mesh: usize,
    pub object_offset: u32,
    pub world_transform: Mat4,
}

/// Shared GPU state needed to upload a scene.
#[derive(Debug)]
pub struct SceneUploadContext<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub layouts: &'a BindGroupLayouts,
    pub sampler: &'a wgpu::Sampler,
    pub fallbacks: &'a FallbackTextures,
    pub textures: &'a TextureUploader,
}

/// Everything about a [`Scene`] that lives on the GPU.
#[derive(Debug)]
pub struct GpuScene {
    pub geometry: SceneGeometry,
    pub materials: Vec<GpuMaterial>,
    pub objects: ObjectBuffer,
    /// `meshes[mesh][primitive]`
    pub meshes: Vec<Vec<GpuPrimitive>>,
    pub instances: Vec<GpuInstance>,
    pub colorway: Option<ColorwayId>,
}

impl GpuScene {
    pub fn upload(context: &SceneUploadContext, scene: &Scene) -> Self {
        let texture_views = context.textures.upload_all(context.device, context.queue, &scene.textures);
        let factory = MaterialFactory {
            device: context.device,
            layout: &context.layouts.material,
            sampler: context.sampler,
            textures: &texture_views,
            fallbacks: context.fallbacks,
        };
        let geometry = SceneGeometry::new(context.device, &scene.meshes);
        let transforms: Vec<Mat4> = scene.instances.iter().map(|instance| instance.world_transform).collect();
        let objects = ObjectBuffer::new(context.device, &context.layouts.object, &transforms);

        Self {
            meshes: describe_primitives(&scene.meshes, &geometry.ranges),
            instances: scene
                .instances
                .iter()
                .enumerate()
                .map(|(index, instance)| GpuInstance {
                    mesh: instance.mesh.index(),
                    object_offset: objects.offset_of(index),
                    world_transform: instance.world_transform,
                })
                .collect(),
            materials: scene.materials.iter().map(|material| factory.create(material)).collect(),
            geometry,
            objects,
            colorway: None,
        }
    }
}

fn describe_primitives(meshes: &[Mesh], ranges: &[Vec<PrimitiveRange>]) -> Vec<Vec<GpuPrimitive>> {
    meshes
        .iter()
        .zip(ranges)
        .map(|(mesh, mesh_ranges)| {
            mesh.primitives
                .iter()
                .zip(mesh_ranges)
                .map(|(primitive, range)| GpuPrimitive {
                    range: *range,
                    material: primitive.material.clone(),
                    local_center: primitive.bounds.center(),
                })
                .collect()
        })
        .collect()
}

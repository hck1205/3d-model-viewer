use super::{FallbackTextures, TextureUploader, create_material_sampler};
use crate::pipeline::BindGroupLayouts;

/// GPU objects created once per renderer and reused by every scene.
#[derive(Debug)]
pub struct SharedResources {
    pub layouts: BindGroupLayouts,
    pub sampler: wgpu::Sampler,
    pub fallbacks: FallbackTextures,
    pub texture_uploader: TextureUploader,
}

impl SharedResources {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self {
            layouts: BindGroupLayouts::new(device),
            sampler: create_material_sampler(device),
            fallbacks: FallbackTextures::new(device, queue),
            texture_uploader: TextureUploader::new(device),
        }
    }
}

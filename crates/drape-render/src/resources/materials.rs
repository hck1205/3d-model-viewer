use drape_core::material::{Material, TextureSlot};
use wgpu::util::DeviceExt;

use super::FallbackTextures;
use crate::pipeline::PipelineKey;
use crate::uniforms::MaterialUniforms;

/// A material ready to bind: uniforms, textures and sampler in one group.
#[derive(Debug)]
pub struct GpuMaterial {
    pub bind_group: wgpu::BindGroup,
    pub pipeline: PipelineKey,
}

/// Builds [`GpuMaterial`]s, substituting neutral fallbacks for missing maps
/// so every material binds the same layout and shares one shader.
#[derive(Debug)]
pub struct MaterialFactory<'a> {
    pub device: &'a wgpu::Device,
    pub layout: &'a wgpu::BindGroupLayout,
    pub sampler: &'a wgpu::Sampler,
    pub textures: &'a [wgpu::TextureView],
    pub fallbacks: &'a FallbackTextures,
}

impl MaterialFactory<'_> {
    pub fn create(&self, material: &Material) -> GpuMaterial {
        let uniforms = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("material uniforms"),
            contents: bytemuck::bytes_of(&MaterialUniforms::from(material)),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        let maps = &material.textures;
        let fallbacks = self.fallbacks;
        let views = [
            self.view_or(maps.base_color, &fallbacks.white_srgb),
            self.view_or(maps.metallic_roughness, &fallbacks.white_linear),
            self.view_or(maps.normal, &fallbacks.flat_normal),
            self.view_or(maps.occlusion, &fallbacks.white_linear),
            self.view_or(maps.emissive, &fallbacks.white_srgb),
        ];

        let mut entries = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: uniforms.as_entire_binding(),
        }];
        entries.extend(views.iter().zip(1..).map(|(view, binding)| wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::TextureView(view),
        }));
        entries.push(wgpu::BindGroupEntry {
            binding: views.len() as u32 + 1,
            resource: wgpu::BindingResource::Sampler(self.sampler),
        });

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: material.name.as_deref(),
            layout: self.layout,
            entries: &entries,
        });
        GpuMaterial {
            bind_group,
            pipeline: PipelineKey::for_material(material),
        }
    }

    fn view_or<'v>(&'v self, slot: Option<TextureSlot>, fallback: &'v wgpu::TextureView) -> &'v wgpu::TextureView {
        slot.map_or(fallback, |slot| &self.textures[slot.texture.0 as usize])
    }
}

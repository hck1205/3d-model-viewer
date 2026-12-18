use drape_core::material::{Material, TextureChannel};
use wgpu::util::DeviceExt;

use super::SharedResources;
use crate::pipeline::{MaterialBindings, PipelineKey};
use crate::uniforms::MaterialUniforms;

/// A material ready to bind: uniforms, textures and sampler in one group.
#[derive(Debug)]
pub struct GpuMaterial {
    pub bind_group: wgpu::BindGroup,
    pub pipeline: PipelineKey,
}

impl GpuMaterial {
    /// Missing maps are replaced by neutral fallbacks, so every material
    /// binds the same layout and is drawn by the same shader.
    pub fn new(
        device: &wgpu::Device,
        shared: &SharedResources,
        scene_textures: &[wgpu::TextureView],
        material: &Material,
    ) -> Self {
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("material uniforms"),
            contents: bytemuck::bytes_of(&MaterialUniforms::from(material)),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let views = TextureChannel::ALL.map(|channel| {
            material
                .textures
                .get(channel)
                .map_or(shared.fallbacks.for_channel(channel), |slot| {
                    &scene_textures[slot.texture.0 as usize]
                })
        });

        let mut entries = vec![wgpu::BindGroupEntry {
            binding: MaterialBindings::UNIFORMS,
            resource: uniforms.as_entire_binding(),
        }];
        entries.extend(
            TextureChannel::ALL
                .iter()
                .zip(views)
                .map(|(&channel, view)| wgpu::BindGroupEntry {
                    binding: MaterialBindings::texture(channel),
                    resource: wgpu::BindingResource::TextureView(view),
                }),
        );
        entries.push(wgpu::BindGroupEntry {
            binding: MaterialBindings::SAMPLER,
            resource: wgpu::BindingResource::Sampler(&shared.sampler),
        });

        Self {
            bind_group: device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: material.name.as_deref(),
                layout: &shared.layouts.material,
                entries: &entries,
            }),
            pipeline: PipelineKey::for_material(material),
        }
    }
}

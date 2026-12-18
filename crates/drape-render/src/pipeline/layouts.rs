use drape_core::material::TextureChannel;

use super::layout_entries::{sampler_entry, texture_entry, uniform_entry};
use crate::uniforms::{FrameUniforms, MaterialUniforms, ObjectUniforms};

/// Binding numbers of the material group (group 1); must match `bindings.wgsl`.
#[derive(Debug)]
pub struct MaterialBindings;

impl MaterialBindings {
    pub const UNIFORMS: u32 = 0;
    pub const SAMPLER: u32 = Self::FIRST_TEXTURE + TextureChannel::COUNT as u32;
    const FIRST_TEXTURE: u32 = 1;

    pub fn texture(channel: TextureChannel) -> u32 {
        Self::FIRST_TEXTURE + channel.index() as u32
    }
}

/// The three bind group layouts shared by every PBR pipeline.
#[derive(Debug)]
pub struct BindGroupLayouts {
    pub frame: wgpu::BindGroupLayout,
    pub material: wgpu::BindGroupLayout,
    pub object: wgpu::BindGroupLayout,
}

impl BindGroupLayouts {
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            frame: create_layout(
                device,
                "frame layout",
                &[uniform_entry(0, size_of::<FrameUniforms>(), false)],
            ),
            material: create_layout(device, "material layout", &material_entries()),
            object: create_layout(
                device,
                "object layout",
                &[uniform_entry(0, size_of::<ObjectUniforms>(), true)],
            ),
        }
    }
}

fn material_entries() -> Vec<wgpu::BindGroupLayoutEntry> {
    let uniforms = uniform_entry(MaterialBindings::UNIFORMS, size_of::<MaterialUniforms>(), false);
    let textures = TextureChannel::ALL.map(|channel| texture_entry(MaterialBindings::texture(channel)));
    let sampler = sampler_entry(MaterialBindings::SAMPLER);
    std::iter::once(uniforms).chain(textures).chain([sampler]).collect()
}

fn create_layout(device: &wgpu::Device, label: &str, entries: &[wgpu::BindGroupLayoutEntry]) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_bindings_are_contiguous_and_end_with_the_sampler() {
        let textures: Vec<u32> = TextureChannel::ALL.map(MaterialBindings::texture).to_vec();
        assert_eq!(textures, [1, 2, 3, 4, 5]);
        assert_eq!(MaterialBindings::SAMPLER, 6);
    }
}

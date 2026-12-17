use std::num::NonZeroU64;

use glam::Mat4;

use crate::uniforms::ObjectUniforms;

/// Transforms of every instance in one uniform buffer, addressed with
/// dynamic offsets: a single bind group serves all draws.
#[derive(Debug)]
pub struct ObjectBuffer {
    pub bind_group: wgpu::BindGroup,
    stride: u32,
}

impl ObjectBuffer {
    pub fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, transforms: &[Mat4]) -> Self {
        let alignment = device.limits().min_uniform_buffer_offset_alignment;
        let stride = aligned_stride(size_of::<ObjectUniforms>() as u32, alignment);
        let contents = pack(transforms, stride as usize);

        let buffer = wgpu::util::DeviceExt::create_buffer_init(
            device,
            &wgpu::util::BufferInitDescriptor {
                label: Some("object uniforms"),
                contents: &contents,
                usage: wgpu::BufferUsages::UNIFORM,
            },
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("object bind group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &buffer,
                    offset: 0,
                    size: NonZeroU64::new(size_of::<ObjectUniforms>() as u64),
                }),
            }],
        });
        Self { bind_group, stride }
    }

    /// Dynamic offset of the instance at `index`.
    pub fn offset_of(&self, index: usize) -> u32 {
        index as u32 * self.stride
    }
}

fn pack(transforms: &[Mat4], stride: usize) -> Vec<u8> {
    // Uniform buffers may not be empty; reserve at least one slot.
    let mut bytes = vec![0u8; stride * transforms.len().max(1)];
    for (slot, transform) in bytes.chunks_exact_mut(stride).zip(transforms) {
        let uniforms = ObjectUniforms::new(transform);
        slot[..size_of::<ObjectUniforms>()].copy_from_slice(bytemuck::bytes_of(&uniforms));
    }
    bytes
}

fn aligned_stride(size: u32, alignment: u32) -> u32 {
    size.div_ceil(alignment) * alignment
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stride_rounds_up_to_alignment() {
        assert_eq!(aligned_stride(128, 256), 256);
        assert_eq!(aligned_stride(256, 256), 256);
        assert_eq!(aligned_stride(300, 256), 512);
    }

    #[test]
    fn empty_scene_still_gets_one_slot() {
        assert_eq!(pack(&[], 256).len(), 256);
    }
}

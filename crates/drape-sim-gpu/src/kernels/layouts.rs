use std::num::NonZeroU64;

use crate::gpu_types::{Batch, StepParams, SurfaceParams};

/// The bind group layouts, one per kind of bind group.
#[derive(Debug)]
pub struct BindGroupLayouts {
    /// Group 0 of every kernel: step parameters and particle state.
    pub state: wgpu::BindGroupLayout,
    /// Group 1 of the constraint kernels: a batch (dynamic offset) and its constraints.
    pub batched: wgpu::BindGroupLayout,
    pub contacts: wgpu::BindGroupLayout,
    pub surface: wgpu::BindGroupLayout,
    pub measure: wgpu::BindGroupLayout,
}

impl BindGroupLayouts {
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            })
        };
        Self {
            state: layout(
                "cloth state",
                &[
                    uniform(0, size_of::<StepParams>(), false),
                    storage(1, false),
                    storage(2, false),
                    storage(3, false),
                ],
            ),
            batched: layout(
                "cloth constraint batch",
                &[uniform(0, size_of::<Batch>(), true), storage(1, true)],
            ),
            contacts: layout("cloth contacts", &[storage(0, true)]),
            surface: layout(
                "cloth surface",
                &[
                    uniform(0, size_of::<SurfaceParams>(), false),
                    storage(1, true),
                    storage(2, true),
                    storage(3, true),
                    storage(4, false),
                ],
            ),
            measure: layout(
                "cloth measurements",
                &[storage(0, true), storage(1, true), storage(2, false)],
            ),
        }
    }
}

fn uniform(binding: u32, size: usize, dynamic_offset: bool) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: dynamic_offset,
            min_binding_size: NonZeroU64::new(size as u64),
        },
    )
}

fn storage(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
    )
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty,
        count: None,
    }
}

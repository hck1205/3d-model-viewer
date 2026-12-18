use std::num::NonZeroU64;

use super::BindGroupLayouts;
use crate::buffers::{ConstraintBuffers, ParticleBuffers, SurfaceBuffers};
use crate::gpu_types::Batch;

/// Every bind group the kernels use, created once per simulation.
#[derive(Debug)]
pub struct BindGroups {
    pub state: wgpu::BindGroup,
    pub links: wgpu::BindGroup,
    pub stitches: wgpu::BindGroup,
    pub contacts: wgpu::BindGroup,
    pub surface: wgpu::BindGroup,
    pub measure: wgpu::BindGroup,
}

/// The buffers the bind groups refer to.
#[derive(Debug, Clone, Copy)]
pub struct BoundBuffers<'a> {
    pub particles: &'a ParticleBuffers,
    pub constraints: &'a ConstraintBuffers,
    pub surface: &'a SurfaceBuffers,
    pub results: &'a wgpu::Buffer,
}

impl BindGroups {
    pub fn new(device: &wgpu::Device, layouts: &BindGroupLayouts, buffers: BoundBuffers<'_>) -> Self {
        let group = |label, layout, resources: &[wgpu::BindingResource<'_>]| {
            let entries: Vec<wgpu::BindGroupEntry<'_>> = resources
                .iter()
                .enumerate()
                .map(|(binding, resource)| wgpu::BindGroupEntry {
                    binding: binding as u32,
                    resource: resource.clone(),
                })
                .collect();
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout,
                entries: &entries,
            })
        };
        let (particles, constraints, surface) = (buffers.particles, buffers.constraints, buffers.surface);
        // The batch uniform is bound one batch wide and moved with dynamic offsets.
        let batch = wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: &constraints.batches,
            offset: 0,
            size: NonZeroU64::new(size_of::<Batch>() as u64),
        });

        Self {
            state: group(
                "cloth state",
                &layouts.state,
                &[
                    whole(&particles.params),
                    whole(&particles.positions),
                    whole(&particles.previous),
                    whole(&particles.velocities),
                ],
            ),
            links: group(
                "cloth links",
                &layouts.batched,
                &[batch.clone(), whole(&constraints.links)],
            ),
            stitches: group(
                "cloth stitches",
                &layouts.batched,
                &[batch, whole(&constraints.stitch_pairs)],
            ),
            contacts: group("cloth contacts", &layouts.contacts, &[whole(&constraints.colliders)]),
            surface: group(
                "cloth surface",
                &layouts.surface,
                &[
                    whole(&surface.params),
                    whole(&surface.indices),
                    whole(&surface.triangle_offsets),
                    whole(&surface.vertex_triangles),
                    whole(&surface.vertices),
                ],
            ),
            measure: group(
                "cloth measurements",
                &layouts.measure,
                &[
                    whole(&particles.snapshot),
                    whole(&constraints.stitch_pairs),
                    whole(buffers.results),
                ],
            ),
        }
    }
}

fn whole(buffer: &wgpu::Buffer) -> wgpu::BindingResource<'_> {
    buffer.as_entire_binding()
}

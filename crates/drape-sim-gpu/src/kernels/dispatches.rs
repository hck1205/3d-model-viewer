use super::{BindGroupLayouts, BindGroups, BoundBuffers, Pipelines};
use crate::buffers::{Dispatch, workgroups_for};
use crate::measurements::Request;

/// The compiled kernels with everything they bind, and the dispatches that
/// cover the cloth: what it takes to record a step.
#[derive(Debug)]
pub struct Kernels {
    pipelines: Pipelines,
    bind_groups: BindGroups,
    particle_workgroups: u32,
    seam_workgroups: u32,
    /// Stretch groups, then bending groups.
    link_dispatches: Vec<Dispatch>,
    stitch_dispatches: Vec<Dispatch>,
}

impl Kernels {
    pub fn new(device: &wgpu::Device, buffers: BoundBuffers<'_>) -> Self {
        let layouts = BindGroupLayouts::new(device);
        let constraints = buffers.constraints;
        Self {
            pipelines: Pipelines::new(device, &layouts),
            bind_groups: BindGroups::new(device, &layouts, buffers),
            particle_workgroups: workgroups_for(buffers.particles.count()),
            seam_workgroups: workgroups_for(constraints.stitch_count),
            link_dispatches: constraints
                .stretch
                .iter()
                .chain(&constraints.bending)
                .copied()
                .collect(),
            stitch_dispatches: constraints.stitches.clone(),
        }
    }

    /// `substeps` XPBD substeps: predict, solve each group of independent
    /// constraints, resolve contacts.
    pub fn record_substeps(&self, encoder: &mut wgpu::CommandEncoder, substeps: u32) {
        let (pipelines, groups) = (&self.pipelines, &self.bind_groups);
        let mut pass = compute_pass(encoder, "cloth substeps");
        pass.set_bind_group(0, &groups.state, &[]);
        for _ in 0..substeps {
            pass.set_pipeline(&pipelines.predict);
            pass.dispatch_workgroups(self.particle_workgroups, 1, 1);

            dispatch_batches(&mut pass, &pipelines.links, &groups.links, &self.link_dispatches);
            dispatch_batches(
                &mut pass,
                &pipelines.stitches,
                &groups.stitches,
                &self.stitch_dispatches,
            );

            pass.set_pipeline(&pipelines.contacts);
            pass.set_bind_group(1, &groups.contacts, &[]);
            pass.dispatch_workgroups(self.particle_workgroups, 1, 1);
        }
    }

    /// Writes positions and smooth normals into the vertex target.
    pub fn record_surface(&self, encoder: &mut wgpu::CommandEncoder) {
        let mut pass = compute_pass(encoder, "cloth surface");
        pass.set_pipeline(&self.pipelines.surface);
        pass.set_bind_group(0, &self.bind_groups.state, &[]);
        pass.set_bind_group(1, &self.bind_groups.surface, &[]);
        pass.dispatch_workgroups(self.particle_workgroups, 1, 1);
    }

    /// Reduces what `request` asks for into the measurement results.
    pub fn record_measurements(&self, encoder: &mut wgpu::CommandEncoder, request: &Request) {
        let mut pass = compute_pass(encoder, "cloth checks");
        pass.set_bind_group(0, &self.bind_groups.state, &[]);
        pass.set_bind_group(1, &self.bind_groups.measure, &[]);
        if request.rest_window.is_some() {
            pass.set_pipeline(&self.pipelines.measure_displacement);
            pass.dispatch_workgroups(self.particle_workgroups, 1, 1);
        }
        if request.seam_gap {
            pass.set_pipeline(&self.pipelines.measure_seam_gap);
            pass.dispatch_workgroups(self.seam_workgroups, 1, 1);
        }
    }
}

/// One dispatch per batch, each binding its batch by dynamic offset.
fn dispatch_batches(
    pass: &mut wgpu::ComputePass<'_>,
    pipeline: &wgpu::ComputePipeline,
    bind_group: &wgpu::BindGroup,
    dispatches: &[Dispatch],
) {
    if dispatches.is_empty() {
        return;
    }
    pass.set_pipeline(pipeline);
    for dispatch in dispatches {
        pass.set_bind_group(1, bind_group, &[dispatch.batch_offset]);
        pass.dispatch_workgroups(dispatch.workgroups, 1, 1);
    }
}

fn compute_pass<'encoder>(encoder: &'encoder mut wgpu::CommandEncoder, label: &str) -> wgpu::ComputePass<'encoder> {
    encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some(label),
        timestamp_writes: None,
    })
}

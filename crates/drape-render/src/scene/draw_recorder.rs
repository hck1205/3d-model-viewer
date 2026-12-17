use super::{DrawList, GpuScene};
use crate::pipeline::{PbrPipelines, PipelineKey};

/// Encodes the draw list into `pass`, skipping redundant state changes.
pub fn record_draws(pass: &mut wgpu::RenderPass<'_>, scene: &GpuScene, pipelines: &PbrPipelines, draws: &DrawList) {
    scene.geometry.bind(pass);

    let mut bound_pipeline: Option<PipelineKey> = None;
    let mut bound_material = None;

    for draw in draws.commands() {
        if bound_pipeline != Some(draw.pipeline) {
            pass.set_pipeline(pipelines.get(draw.pipeline));
            bound_pipeline = Some(draw.pipeline);
        }
        if bound_material != Some(draw.material) {
            pass.set_bind_group(1, &scene.materials[draw.material.index()].bind_group, &[]);
            bound_material = Some(draw.material);
        }
        pass.set_bind_group(2, &scene.objects.bind_group, &[draw.object_offset]);

        let range = draw.range;
        let indices = range.first_index..range.first_index + range.index_count;
        pass.draw_indexed(indices, range.base_vertex, 0..1);
    }
}

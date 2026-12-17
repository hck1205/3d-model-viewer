use drape_core::geometry::Vertex;

use super::{BindGroupLayouts, PipelineKey};
use crate::gpu::DEPTH_FORMAT;
use crate::shaders;

/// Every PBR pipeline variant, indexed by [`PipelineKey::index`].
#[derive(Debug)]
pub struct PbrPipelines {
    pipelines: Vec<wgpu::RenderPipeline>,
}

/// Formats and sample count the pipelines render into.
#[derive(Debug, Clone, Copy)]
pub struct TargetDescription {
    pub color_format: wgpu::TextureFormat,
    pub sample_count: u32,
}

impl PbrPipelines {
    pub fn new(device: &wgpu::Device, layouts: &BindGroupLayouts, target: TargetDescription) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("pbr shader"),
            source: wgpu::ShaderSource::Wgsl(shaders::PBR.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pbr pipeline layout"),
            bind_group_layouts: &[Some(&layouts.frame), Some(&layouts.material), Some(&layouts.object)],
            ..Default::default()
        });

        let pipelines = PipelineKey::ALL
            .iter()
            .map(|&key| create_pipeline(device, &layout, &shader, target, key))
            .collect();
        Self { pipelines }
    }

    pub fn get(&self, key: PipelineKey) -> &wgpu::RenderPipeline {
        &self.pipelines[key.index()]
    }
}

const VERTEX_ATTRIBUTES: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![
    0 => Float32x3, // position
    1 => Float32x3, // normal
    2 => Float32x2, // uv
];

fn create_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    target: TargetDescription,
    key: PipelineKey,
) -> wgpu::RenderPipeline {
    let label = format!("pbr pipeline {key:?}");
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(&label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: Vertex::SIZE_IN_BYTES as wgpu::BufferAddress,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &VERTEX_ATTRIBUTES,
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: (!key.double_sided).then_some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(depth_state(key)),
        multisample: wgpu::MultisampleState {
            count: target.sample_count,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: target.color_format,
                blend: key.blended.then_some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Reverse-Z: nearer fragments have *greater* depth. Blended surfaces test
/// against depth but do not write it, so sheer layers never hide each other.
fn depth_state(key: PipelineKey) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(!key.blended),
        depth_compare: Some(wgpu::CompareFunction::Greater),
        stencil: Default::default(),
        bias: Default::default(),
    }
}

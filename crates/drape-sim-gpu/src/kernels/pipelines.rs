use super::BindGroupLayouts;
use crate::shaders;

/// One compute pipeline per kernel.
#[derive(Debug)]
pub struct Pipelines {
    pub predict: wgpu::ComputePipeline,
    pub links: wgpu::ComputePipeline,
    pub stitches: wgpu::ComputePipeline,
    pub contacts: wgpu::ComputePipeline,
    pub surface: wgpu::ComputePipeline,
    pub measure_displacement: wgpu::ComputePipeline,
    pub measure_seam_gap: wgpu::ComputePipeline,
}

impl Pipelines {
    pub fn new(device: &wgpu::Device, layouts: &BindGroupLayouts) -> Self {
        let builder = PipelineBuilder { device, layouts };
        let measure = builder.module("cloth measure kernels", shaders::MEASURE);
        Self {
            predict: builder.pipeline("predict", &builder.module("cloth predict", shaders::PREDICT), None),
            links: builder.pipeline(
                "solve_links",
                &builder.module("cloth links", shaders::LINKS),
                Some(&layouts.batched),
            ),
            stitches: builder.pipeline(
                "solve_stitches",
                &builder.module("cloth stitches", shaders::STITCHES),
                Some(&layouts.batched),
            ),
            contacts: builder.pipeline(
                "resolve_contacts",
                &builder.module("cloth contacts", shaders::CONTACTS),
                Some(&layouts.contacts),
            ),
            surface: builder.pipeline(
                "write_surface",
                &builder.module("cloth surface", shaders::SURFACE),
                Some(&layouts.surface),
            ),
            measure_displacement: builder.pipeline("measure_displacement", &measure, Some(&layouts.measure)),
            measure_seam_gap: builder.pipeline("measure_seam_gap", &measure, Some(&layouts.measure)),
        }
    }
}

struct PipelineBuilder<'a> {
    device: &'a wgpu::Device,
    layouts: &'a BindGroupLayouts,
}

impl PipelineBuilder<'_> {
    fn module(&self, label: &str, source: &str) -> wgpu::ShaderModule {
        self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        })
    }

    /// The pipeline for `entry_point`, binding the shared state as group 0
    /// and `kernel_layout`, if any, as group 1.
    fn pipeline(
        &self,
        entry_point: &str,
        module: &wgpu::ShaderModule,
        kernel_layout: Option<&wgpu::BindGroupLayout>,
    ) -> wgpu::ComputePipeline {
        let layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(entry_point),
            bind_group_layouts: &[Some(&self.layouts.state), kernel_layout],
            ..Default::default()
        });
        self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(entry_point),
            layout: Some(&layout),
            module,
            entry_point: Some(entry_point),
            compilation_options: Default::default(),
            cache: None,
        })
    }
}

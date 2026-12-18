use drape_core::camera::CameraView;
use drape_core::geometry::Vertex;
use drape_core::scene::{ColorwayId, MeshId, Scene};

use crate::RenderError;
use crate::gpu::{GpuContext, RenderTargets, SurfaceState};
use crate::pipeline::{PbrPipelines, TargetDescription};
use crate::resources::{SharedResources, VertexSlot};
use crate::scene::{DrawList, GpuScene, record_draws};
use crate::settings::RenderSettings;
use crate::uniforms::{FrameBindings, FrameUniforms};

/// Public entry point of the rendering engine.
///
/// Owns every GPU object. Typical use: create once per window or canvas,
/// [`load_scene`](Self::load_scene), then call [`render`](Self::render)
/// for each frame and [`resize`](Self::resize) when the surface changes.
#[derive(Debug)]
pub struct Renderer {
    gpu: GpuContext,
    surface: SurfaceState,
    targets: RenderTargets,
    pipelines: PbrPipelines,
    shared: SharedResources,
    frame_bindings: FrameBindings,
    scene: Option<GpuScene>,
    draw_list: DrawList,
    settings: RenderSettings,
}

impl Renderer {
    pub async fn new(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        size: (u32, u32),
        settings: RenderSettings,
    ) -> Result<Self, RenderError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
        let raw_surface = instance.create_surface(target)?;
        let gpu = GpuContext::new(&instance, &raw_surface).await?;
        let surface = SurfaceState::new(raw_surface, &gpu.adapter, &gpu.device, size.0, size.1)?;

        let target = TargetDescription {
            color_format: surface.view_format(),
            sample_count: gpu.supported_sample_count(surface.view_format(), settings.msaa_samples),
        };
        let shared = SharedResources::new(&gpu.device, &gpu.queue);

        Ok(Self {
            targets: RenderTargets::new(&gpu.device, target.color_format, surface.size(), target.sample_count),
            pipelines: PbrPipelines::new(&gpu.device, &shared.layouts, target),
            frame_bindings: FrameBindings::new(&gpu.device, &shared.layouts.frame),
            scene: None,
            draw_list: DrawList::default(),
            shared,
            surface,
            gpu,
            settings,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.surface.resize(&self.gpu.device, width, height);
        self.targets = RenderTargets::new(
            &self.gpu.device,
            self.surface.view_format(),
            self.surface.size(),
            self.targets.sample_count(),
        );
    }

    pub fn aspect_ratio(&self) -> f32 {
        let (width, height) = self.surface.size();
        width as f32 / height as f32
    }

    /// Uploads `scene`, replacing any previously loaded one.
    pub fn load_scene(&mut self, scene: &Scene) {
        self.scene = Some(GpuScene::upload(&self.gpu, &self.shared, scene));
    }

    /// Replaces the vertices of one primitive of the loaded scene, e.g. a
    /// simulated cloth. Index data stays as loaded. Returns `false` if the
    /// primitive does not exist or the vertex count differs.
    pub fn update_vertices(&mut self, mesh: MeshId, primitive: usize, vertices: &[Vertex]) -> bool {
        self.scene.as_ref().is_some_and(|scene| {
            scene
                .geometry
                .write_vertices(&self.gpu.queue, mesh.index(), primitive, vertices)
        })
    }

    /// Where a primitive's vertices live on the GPU, so a compute shader
    /// (e.g. a GPU cloth solver) can write them directly.
    pub fn vertex_slot(&self, mesh: MeshId, primitive: usize) -> Option<VertexSlot<'_>> {
        self.scene.as_ref()?.geometry.vertex_slot(mesh.index(), primitive)
    }

    /// The device and queue everything is rendered with, for GPU work that
    /// shares resources with the renderer.
    pub fn device_and_queue(&self) -> (&wgpu::Device, &wgpu::Queue) {
        (&self.gpu.device, &self.gpu.queue)
    }

    /// Switches colorway instantly: only material bindings change.
    pub fn set_colorway(&mut self, colorway: Option<ColorwayId>) {
        if let Some(scene) = &mut self.scene {
            scene.colorway = colorway;
        }
    }

    pub fn settings_mut(&mut self) -> &mut RenderSettings {
        &mut self.settings
    }

    pub fn render(&mut self, camera: &CameraView) -> Result<(), RenderError> {
        let Some(frame) = self.surface.acquire(&self.gpu.device)? else {
            return Ok(());
        };
        self.frame_bindings
            .update(&self.gpu.queue, &FrameUniforms::new(camera, &self.settings));
        if let Some(scene) = &self.scene {
            self.draw_list.rebuild(scene, camera.eye);
        }

        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        self.encode_scene_pass(&mut encoder, &frame.view);
        self.gpu.queue.submit(std::iter::once(encoder.finish()));
        self.gpu.queue.present(frame.texture);
        Ok(())
    }

    fn encode_scene_pass(&self, encoder: &mut wgpu::CommandEncoder, output: &wgpu::TextureView) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene pass"),
            color_attachments: &[Some(self.targets.color_attachment(output, self.settings.background))],
            depth_stencil_attachment: Some(self.targets.depth_attachment()),
            ..Default::default()
        });

        if let Some(scene) = &self.scene {
            pass.set_bind_group(0, &self.frame_bindings.bind_group, &[]);
            record_draws(&mut pass, scene, &self.pipelines, &self.draw_list);
        }
    }
}

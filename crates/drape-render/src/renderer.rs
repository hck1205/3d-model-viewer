use drape_core::camera::CameraView;
use drape_core::scene::{ColorwayId, Scene};

use crate::RenderError;
use crate::gpu::{GpuContext, RenderTargets, SurfaceState};
use crate::pipeline::{BindGroupLayouts, PbrPipelines, pbr_pipelines::TargetDescription};
use crate::resources::{FallbackTextures, TextureUploader, create_material_sampler};
use crate::scene::{DrawList, GpuScene, SceneUploadContext, record_draws};
use crate::settings::RenderSettings;
use crate::uniforms::{FrameBindings, FrameUniforms};

/// Public entry point of the rendering engine.
///
/// Owns every GPU object. Typical use: create once per window or canvas,
/// [`load_scene`](Self::load_scene), then call [`render`](Self::render)
/// every frame and [`resize`](Self::resize) when the surface changes.
#[derive(Debug)]
pub struct Renderer {
    gpu: GpuContext,
    surface: SurfaceState,
    targets: RenderTargets,
    layouts: BindGroupLayouts,
    pipelines: PbrPipelines,
    frame_bindings: FrameBindings,
    sampler: wgpu::Sampler,
    fallbacks: FallbackTextures,
    texture_uploader: TextureUploader,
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

        let target_description = TargetDescription {
            color_format: surface.view_format(),
            sample_count: gpu.supported_sample_count(surface.view_format(), settings.msaa_samples),
        };
        let layouts = BindGroupLayouts::new(&gpu.device);

        Ok(Self {
            targets: RenderTargets::new(&gpu.device, target_description.color_format, surface.size(), target_description.sample_count),
            pipelines: PbrPipelines::new(&gpu.device, &layouts, target_description),
            frame_bindings: FrameBindings::new(&gpu.device, &layouts.frame),
            sampler: create_material_sampler(&gpu.device),
            fallbacks: FallbackTextures::new(&gpu.device, &gpu.queue),
            texture_uploader: TextureUploader::new(&gpu.device),
            scene: None,
            draw_list: DrawList::default(),
            layouts,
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
        let context = SceneUploadContext {
            device: &self.gpu.device,
            queue: &self.gpu.queue,
            layouts: &self.layouts,
            sampler: &self.sampler,
            fallbacks: &self.fallbacks,
            textures: &self.texture_uploader,
        };
        self.scene = Some(GpuScene::upload(&context, scene));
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
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: self.targets.depth_view(),
                depth_ops: Some(wgpu::Operations {
                    // Reverse-Z: 0.0 is the far plane.
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });

        if let Some(scene) = &self.scene {
            pass.set_bind_group(0, &self.frame_bindings.bind_group, &[]);
            record_draws(&mut pass, scene, &self.pipelines, &self.draw_list);
        }
    }
}

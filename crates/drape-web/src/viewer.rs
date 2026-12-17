use drape_core::camera::{OrbitCamera, Projection};
use drape_core::scene::{ColorwayId, Scene};
use drape_core::time::FrameTimer;
use drape_render::{RenderSettings, Renderer};
use glam::Vec2;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

/// A garment viewer rendering into one `<canvas>` with WebGPU.
///
/// Rendering is on demand: [`render`](Self::render) reports whether the
/// view is still changing, so the caller can stop requesting animation
/// frames while the garment is at rest and save battery and GPU time.
#[wasm_bindgen]
#[derive(Debug)]
pub struct DrapeViewer {
    renderer: Renderer,
    camera: OrbitCamera,
    timer: FrameTimer,
    scene: Option<Scene>,
    colorway: Option<ColorwayId>,
    viewport_height: f32,
    idle: bool,
}

#[wasm_bindgen]
impl DrapeViewer {
    /// Creates a viewer for `canvas`. The canvas' pixel size must already be set.
    pub async fn create(canvas: HtmlCanvasElement) -> Result<DrapeViewer, JsError> {
        let size = (canvas.width(), canvas.height());
        let renderer = Renderer::new(wgpu::SurfaceTarget::Canvas(canvas), size, RenderSettings::default()).await?;

        Ok(Self {
            renderer,
            camera: OrbitCamera::new(Projection::default()),
            timer: FrameTimer::default(),
            scene: None,
            colorway: None,
            viewport_height: size.1 as f32,
            idle: true,
        })
    }

    /// Replaces the displayed garment with a binary glTF (`.glb`) file.
    #[wasm_bindgen(js_name = loadGlb)]
    pub fn load_glb(&mut self, bytes: &[u8]) -> Result<(), JsError> {
        let scene = drape_assets::load_gltf_from_bytes(bytes)?;
        self.renderer.load_scene(&scene);
        self.camera.frame(&scene.bounds());
        self.colorway = None;
        self.scene = Some(scene);
        Ok(())
    }

    /// Call when the canvas' pixel size changes.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.renderer.resize(width, height);
        self.viewport_height = height as f32;
    }

    /// Draws one frame at `timestamp_ms` (from `requestAnimationFrame`).
    /// Returns `true` while another frame is needed.
    pub fn render(&mut self, timestamp_ms: f64) -> Result<bool, JsError> {
        if self.idle {
            // Resuming after a pause: start from a zero time step, not a jump.
            self.timer.reset();
        }
        self.camera.update(self.timer.tick(timestamp_ms / 1000.0));
        self.renderer.render(&self.camera.view(self.renderer.aspect_ratio()))?;

        self.idle = !self.camera.is_animating();
        Ok(!self.idle)
    }

    /// Orbits by a drag of (`dx`, `dy`) canvas pixels.
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.camera.orbit_by_pixels(Vec2::new(dx, dy), self.viewport_height);
    }

    /// Pans by a drag of (`dx`, `dy`) canvas pixels.
    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.camera.pan_by_pixels(Vec2::new(dx, dy), self.viewport_height);
    }

    /// Zooms by wheel `steps`; positive moves closer.
    pub fn zoom(&mut self, steps: f32) {
        self.camera.zoom(steps);
    }

    /// Re-centres the whole garment in view.
    #[wasm_bindgen(js_name = frameGarment)]
    pub fn frame_garment(&mut self) {
        if let Some(scene) = &self.scene {
            self.camera.frame(&scene.bounds());
        }
    }

    #[wasm_bindgen(js_name = setTurntable)]
    pub fn set_turntable(&mut self, enabled: bool) {
        self.camera.turntable.enabled = enabled;
    }

    #[wasm_bindgen(js_name = setExposure)]
    pub fn set_exposure(&mut self, exposure: f32) {
        self.renderer.settings_mut().exposure = exposure.max(0.0);
    }

    /// Names of the garment's colorways, in index order.
    pub fn colorways(&self) -> Vec<String> {
        self.scene.as_ref().map(|scene| scene.colorways.clone()).unwrap_or_default()
    }

    /// Index of the active colorway, or `undefined` for the default materials.
    #[wasm_bindgen(js_name = activeColorway)]
    pub fn active_colorway(&self) -> Option<u32> {
        self.colorway.map(|id| id.0)
    }

    /// Activates colorway `index`, or the default materials for `undefined`.
    #[wasm_bindgen(js_name = setColorway)]
    pub fn set_colorway(&mut self, index: Option<u32>) -> Result<(), JsError> {
        let count = self.scene.as_ref().map_or(0, |scene| scene.colorways.len());
        if let Some(index) = index.filter(|&index| index as usize >= count) {
            return Err(JsError::new(&format!("colorway {index} does not exist ({count} available)")));
        }
        self.colorway = index.map(ColorwayId);
        self.renderer.set_colorway(self.colorway);
        Ok(())
    }
}

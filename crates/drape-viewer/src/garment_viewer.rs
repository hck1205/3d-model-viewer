use drape_core::camera::{OrbitCamera, Projection};
use drape_core::scene::{ColorwayId, Scene};
use drape_core::time::FrameTimer;
use drape_render::{RenderSettings, Renderer, SurfaceTarget};
use glam::Vec2;

use crate::ViewerError;
use crate::simulation::{ClothPlayback, ClothSolver, DrapeDemo, DrapeScene};

/// A garment on screen, with its camera and colorway state, optionally
/// draped by the cloth simulation.
///
/// Rendering is on demand: [`render`](Self::render) reports whether the
/// view is still changing (camera moving or cloth settling), so callers stop
/// scheduling frames while the garment is at rest and the GPU stays idle.
#[derive(Debug)]
pub struct GarmentViewer {
    renderer: Renderer,
    camera: OrbitCamera,
    timer: FrameTimer,
    scene: Option<Scene>,
    colorway: Option<ColorwayId>,
    drape: Option<ActiveDrape>,
    cloth_solver: ClothSolver,
    viewport_height: f32,
    at_rest: bool,
}

impl GarmentViewer {
    pub async fn new(
        target: impl Into<SurfaceTarget<'static>>,
        size: (u32, u32),
        settings: RenderSettings,
    ) -> Result<Self, ViewerError> {
        Ok(Self {
            renderer: Renderer::new(target, size, settings).await?,
            camera: OrbitCamera::new(Projection::default()),
            timer: FrameTimer::default(),
            scene: None,
            colorway: None,
            drape: None,
            cloth_solver: ClothSolver::default(),
            viewport_height: size.1 as f32,
            at_rest: true,
        })
    }

    /// Shows `scene` from the front, with its default materials.
    pub fn load_scene(&mut self, scene: Scene) {
        self.renderer.load_scene(&scene);
        self.camera.frame(&scene.bounds());
        self.colorway = None;
        self.drape = None;
        self.scene = Some(scene);
    }

    /// Replaces the garment with `demo`: cloth that is sewn (if it has
    /// seams), drapes onto a mannequin and settles. Frames keep coming until
    /// it comes to rest. The cloth runs on the [`cloth_solver`](Self::cloth_solver).
    pub fn load_drape_demo(&mut self, demo: DrapeDemo) {
        let drape = DrapeScene::new(demo);
        self.load_scene(drape.scene);
        let playback = ClothPlayback::new(
            drape.simulation,
            drape.vertices,
            DrapeScene::CLOTH_MESH,
            self.cloth_solver,
            &self.renderer,
        );
        self.drape = Some(ActiveDrape { demo, playback });
    }

    /// Where cloth is simulated: the solver chosen, or the one a running
    /// drape demo actually uses (the CPU, if the GPU could not take it).
    pub fn cloth_solver(&self) -> ClothSolver {
        self.drape
            .as_ref()
            .map_or(self.cloth_solver, |drape| drape.playback.solver())
    }

    /// Simulates cloth on `solver` from now on; a running drape demo starts
    /// over on it.
    pub fn set_cloth_solver(&mut self, solver: ClothSolver) {
        self.cloth_solver = solver;
        if let Some(demo) = self.drape_demo() {
            self.load_drape_demo(demo);
        }
    }

    /// Drops the cloth again; does nothing without a drape demo.
    pub fn restart_drape(&mut self) {
        if let Some(drape) = &mut self.drape {
            drape.playback.restart();
        }
    }

    /// The drape demo being shown, if any.
    pub fn drape_demo(&self) -> Option<DrapeDemo> {
        self.drape.as_ref().map(|drape| drape.demo)
    }

    /// Loads a binary glTF (`.glb`) from memory.
    pub fn load_glb(&mut self, bytes: &[u8]) -> Result<(), ViewerError> {
        self.load_scene(drape_assets::load_gltf_from_bytes(bytes)?);
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.renderer.resize(width, height);
        self.viewport_height = height as f32;
    }

    /// Draws one frame at `now_seconds` (any monotonic clock).
    /// Returns `true` while another frame is needed.
    pub fn render(&mut self, now_seconds: f64) -> Result<bool, ViewerError> {
        if self.at_rest {
            // Resuming after a pause: start from a zero time step, not a jump.
            self.timer.reset();
        }
        let elapsed = self.timer.tick(now_seconds);
        self.camera.update(elapsed);
        let cloth_moving = self.advance_drape(elapsed);
        self.renderer.render(&self.camera.view(self.renderer.aspect_ratio()))?;

        self.at_rest = !self.camera.is_animating() && !cloth_moving;
        Ok(!self.at_rest)
    }

    /// Steps the cloth and uploads its new shape. Returns `true` while it moves.
    fn advance_drape(&mut self, elapsed: f32) -> bool {
        let Some(drape) = &mut self.drape else {
            return false;
        };
        let moving = drape.playback.advance(elapsed);
        drape.playback.upload(&mut self.renderer);
        moving
    }

    /// Orbits by a pointer drag of `pixels`.
    pub fn orbit(&mut self, pixels: Vec2) {
        self.camera.orbit_by_pixels(pixels, self.viewport_height);
    }

    /// Pans by a pointer drag of `pixels`.
    pub fn pan(&mut self, pixels: Vec2) {
        self.camera.pan_by_pixels(pixels, self.viewport_height);
    }

    /// Zooms by wheel `steps`; positive moves closer.
    pub fn zoom(&mut self, steps: f32) {
        self.camera.zoom(steps);
    }

    /// Re-centres the whole garment in view.
    pub fn frame_garment(&mut self) {
        if let Some(scene) = &self.scene {
            self.camera.frame(&scene.bounds());
        }
    }

    pub fn turntable_enabled(&self) -> bool {
        self.camera.turntable.enabled
    }

    pub fn set_turntable(&mut self, enabled: bool) {
        self.camera.turntable.enabled = enabled;
    }

    pub fn set_exposure(&mut self, exposure: f32) {
        self.renderer.settings_mut().exposure = exposure.max(0.0);
    }

    /// Colorway names of the loaded garment, in index order.
    pub fn colorways(&self) -> &[String] {
        self.scene.as_ref().map_or(&[], |scene| &scene.colorways)
    }

    pub fn active_colorway(&self) -> Option<ColorwayId> {
        self.colorway
    }

    /// Name of the active colorway, or `None` for the default materials.
    pub fn active_colorway_name(&self) -> Option<&str> {
        let scene = self.scene.as_ref()?;
        scene.colorway_name(self.colorway?)
    }

    /// Activates `colorway`, or the default materials for `None`.
    pub fn set_colorway(&mut self, colorway: Option<ColorwayId>) -> Result<(), ViewerError> {
        if let Some(id) = colorway {
            self.ensure_colorway_exists(id)?;
        }
        self.apply_colorway(colorway);
        Ok(())
    }

    /// Advances to the next colorway, wrapping back to the defaults.
    pub fn cycle_colorway(&mut self) {
        let next = self.scene.as_ref().and_then(|scene| scene.next_colorway(self.colorway));
        self.apply_colorway(next);
    }

    fn ensure_colorway_exists(&self, id: ColorwayId) -> Result<(), ViewerError> {
        if self.scene.as_ref().is_some_and(|scene| scene.has_colorway(id)) {
            Ok(())
        } else {
            Err(ViewerError::UnknownColorway {
                index: id.0,
                available: self.colorways().len(),
            })
        }
    }

    fn apply_colorway(&mut self, colorway: Option<ColorwayId>) {
        self.colorway = colorway;
        self.renderer.set_colorway(colorway);
    }
}

/// A drape demo in progress.
#[derive(Debug)]
struct ActiveDrape {
    demo: DrapeDemo,
    playback: ClothPlayback,
}

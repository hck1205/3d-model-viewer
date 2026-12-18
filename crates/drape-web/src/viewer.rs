use drape_core::scene::ColorwayId;
use drape_viewer::{ClothSolver, DemoGarment, DrapeDemo, FabricPreset, GarmentViewer, RenderSettings, SurfaceTarget};
use glam::Vec2;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

/// JavaScript handle to a [`GarmentViewer`] rendering into a `<canvas>`.
#[wasm_bindgen]
#[derive(Debug)]
pub struct DrapeViewer {
    viewer: GarmentViewer,
}

#[wasm_bindgen]
impl DrapeViewer {
    /// Creates a viewer for `canvas`. The canvas' pixel size must already be set.
    pub async fn create(canvas: HtmlCanvasElement) -> Result<DrapeViewer, JsError> {
        let size = (canvas.width(), canvas.height());
        let viewer = GarmentViewer::new(SurfaceTarget::Canvas(canvas), size, RenderSettings::default()).await?;
        Ok(Self { viewer })
    }

    /// Replaces the displayed garment with a binary glTF (`.glb`) file.
    #[wasm_bindgen(js_name = loadGlb)]
    pub fn load_glb(&mut self, bytes: &[u8]) -> Result<(), JsError> {
        Ok(self.viewer.load_glb(bytes)?)
    }

    /// Replaces the garment with a simulated `garment` (see [`garments`](Self::garments))
    /// of `fabric` (see [`fabrics`](Self::fabrics)) that is sewn and draped
    /// on a mannequin. Keep rendering until `render` returns `false`.
    #[wasm_bindgen(js_name = loadDrapeDemo)]
    pub fn load_drape_demo(&mut self, garment: &str, fabric: &str) -> Result<(), JsError> {
        let demo = DrapeDemo::new(garment.parse()?, fabric.parse()?);
        self.viewer.load_drape_demo(demo);
        Ok(())
    }

    /// Drops the cloth again from the start.
    #[wasm_bindgen(js_name = restartDrape)]
    pub fn restart_drape(&mut self) {
        self.viewer.restart_drape();
    }

    /// The garment being draped, or `undefined` when showing a garment file.
    #[wasm_bindgen(js_name = drapeGarment)]
    pub fn drape_garment(&self) -> Option<String> {
        self.viewer.drape_demo().map(|demo| demo.garment.name().to_owned())
    }

    /// The fabric being draped, or `undefined` when showing a garment file.
    #[wasm_bindgen(js_name = drapeFabric)]
    pub fn drape_fabric(&self) -> Option<String> {
        self.viewer.drape_demo().map(|demo| demo.fabric.name().to_owned())
    }

    /// Garment names accepted by `loadDrapeDemo`.
    pub fn garments() -> Vec<String> {
        DemoGarment::ALL
            .iter()
            .map(|garment| garment.name().to_owned())
            .collect()
    }

    /// Where cloth is simulated: `"gpu"` or `"cpu"`.
    #[wasm_bindgen(js_name = clothSolver)]
    pub fn cloth_solver(&self) -> String {
        self.viewer.cloth_solver().name().to_owned()
    }

    /// Simulates cloth on `solver` (see [`cloth_solvers`](Self::cloth_solvers));
    /// a running drape demo starts over on it.
    #[wasm_bindgen(js_name = setClothSolver)]
    pub fn set_cloth_solver(&mut self, solver: &str) -> Result<(), JsError> {
        self.viewer.set_cloth_solver(solver.parse()?);
        Ok(())
    }

    /// Solver names accepted by `setClothSolver`.
    #[wasm_bindgen(js_name = clothSolvers)]
    pub fn cloth_solvers() -> Vec<String> {
        ClothSolver::ALL.iter().map(|solver| solver.name().to_owned()).collect()
    }

    /// Fabric names accepted by `loadDrapeDemo`.
    pub fn fabrics() -> Vec<String> {
        FabricPreset::ALL
            .iter()
            .map(|fabric| fabric.name().to_owned())
            .collect()
    }

    /// Call when the canvas' pixel size changes.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.viewer.resize(width, height);
    }

    /// Draws one frame at `timestamp_ms` (from `requestAnimationFrame`).
    /// Returns `true` while another frame is needed.
    pub fn render(&mut self, timestamp_ms: f64) -> Result<bool, JsError> {
        Ok(self.viewer.render(timestamp_ms / 1000.0)?)
    }

    /// Orbits by a drag of (`dx`, `dy`) canvas pixels.
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.viewer.orbit(Vec2::new(dx, dy));
    }

    /// Pans by a drag of (`dx`, `dy`) canvas pixels.
    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.viewer.pan(Vec2::new(dx, dy));
    }

    /// Zooms by wheel `steps`; positive moves closer.
    pub fn zoom(&mut self, steps: f32) {
        self.viewer.zoom(steps);
    }

    #[wasm_bindgen(js_name = frameGarment)]
    pub fn frame_garment(&mut self) {
        self.viewer.frame_garment();
    }

    #[wasm_bindgen(js_name = setTurntable)]
    pub fn set_turntable(&mut self, enabled: bool) {
        self.viewer.set_turntable(enabled);
    }

    #[wasm_bindgen(js_name = setExposure)]
    pub fn set_exposure(&mut self, exposure: f32) {
        self.viewer.set_exposure(exposure);
    }

    /// Names of the garment's colorways, in index order.
    pub fn colorways(&self) -> Vec<String> {
        self.viewer.colorways().to_vec()
    }

    /// Index of the active colorway, or `undefined` for the default materials.
    #[wasm_bindgen(js_name = activeColorway)]
    pub fn active_colorway(&self) -> Option<u32> {
        self.viewer.active_colorway().map(|id| id.0)
    }

    /// Activates colorway `index`, or the default materials for `undefined`.
    #[wasm_bindgen(js_name = setColorway)]
    pub fn set_colorway(&mut self, index: Option<u32>) -> Result<(), JsError> {
        Ok(self.viewer.set_colorway(index.map(ColorwayId))?)
    }
}

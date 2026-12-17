//! Native desktop app for the Drape garment engine, used during development.
//!
//! Usage: `drape-desktop <model.glb>`

mod app;
mod cli;
mod clock;
mod input;

use anyhow::Context;
use winit::event_loop::EventLoop;

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,wgpu_core=warn,wgpu_hal=warn"))
        .init();

    let args = cli::ViewerArgs::from_env()?;
    let scene = drape_assets::load_gltf(&args.model_path)
        .with_context(|| format!("loading {}", args.model_path.display()))?;

    let event_loop = EventLoop::new().context("creating the event loop")?;
    let mut app = app::ViewerApp::new(scene, args.window_title());
    event_loop.run_app(&mut app).context("running the event loop")?;
    app.into_result()
}

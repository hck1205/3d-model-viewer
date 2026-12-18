//! Native desktop app for the Drape garment engine, used during development.
//!
//! Usage:
//! - `drape-desktop <model.glb>` shows a garment file;
//! - `drape-desktop --drape [poncho|top] [silk|cotton|denim]` sews and drapes
//!   a garment onto a mannequin.

mod app;
mod cli;
mod clock;
mod input;

use anyhow::Context;
use winit::event_loop::EventLoop;

use crate::app::Startup;
use crate::cli::{Content, ViewerArgs};

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,wgpu_core=warn,wgpu_hal=warn"))
        .init();

    let args = ViewerArgs::from_env()?;
    let startup = match &args.content {
        Content::Model(path) => {
            Startup::Garment(drape_assets::load_gltf(path).with_context(|| format!("loading {}", path.display()))?)
        }
        Content::Drape { demo, solver } => Startup::Drape {
            demo: *demo,
            solver: *solver,
        },
    };

    let event_loop = EventLoop::new().context("creating the event loop")?;
    let mut app = app::ViewerApp::new(startup, args.window_title());
    event_loop.run_app(&mut app).context("running the event loop")?;
    app.into_result()
}

//! Device, surface and render-target management.

mod context;
mod render_targets;
mod surface;

pub use context::GpuContext;
pub use render_targets::{DEPTH_FORMAT, RenderTargets};
pub use surface::SurfaceState;

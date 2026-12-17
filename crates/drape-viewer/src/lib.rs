//! The garment viewer every front-end shares.
//!
//! [`GarmentViewer`] combines the renderer with the interaction model:
//! loading a garment, framing it, orbiting, colorways, turntable and
//! on-demand rendering. Front-ends (desktop window, web canvas) only
//! translate platform events into these calls.

mod error;
mod garment_viewer;

pub use drape_render::{RenderSettings, SurfaceTarget};
pub use error::ViewerError;
pub use garment_viewer::GarmentViewer;

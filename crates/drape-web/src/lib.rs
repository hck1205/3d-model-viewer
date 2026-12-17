//! WebAssembly bindings for the Drape garment viewer.
//!
//! Only the engine lives here. Browser integration (pointer events, canvas
//! resizing, animation frames) belongs to the JavaScript SDK in `web/sdk`,
//! which drives [`viewer::DrapeViewer`] through a handful of cheap calls.
#![cfg(target_arch = "wasm32")]

mod bootstrap;
mod viewer;

pub use viewer::DrapeViewer;

//! WebAssembly bindings for the Drape garment viewer.
//!
//! A thin translation layer: JavaScript types in, [`drape_viewer`] calls out.
//! Browser integration (pointer events, canvas resizing, animation frames)
//! belongs to the JavaScript SDK in `web/sdk`.
#![cfg(target_arch = "wasm32")]

mod bootstrap;
mod viewer;

pub use viewer::DrapeViewer;

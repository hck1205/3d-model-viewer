//! Platform-agnostic domain model for the Drape garment viewer.
//!
//! This crate knows nothing about GPUs, windows or file formats. It describes
//! *what* is viewed (geometry, fabric materials, colorways) and *from where*
//! (cameras), so importers and renderers can evolve independently.

pub mod camera;
pub mod geometry;
pub mod material;
pub mod scene;
pub mod time;

//! WebGPU compute backend for the [`drape_sim`] cloth solver.
//!
//! [`GpuClothSimulation`] runs a [`drape_sim::ClothSimulation`]'s model on
//! the GPU and writes the draped surface straight into a renderer's vertex
//! buffer, so a frame moves no cloth data between CPU and GPU.
//!
//! Gauss–Seidel is sequential, so constraints are grouped such that no two
//! in a group share a particle: each group becomes one parallel dispatch,
//! and the result equals the CPU solver's, which walks the same order.

mod buffers;
mod gpu_types;
mod kernels;
mod measurements;
mod seam_watch;
mod shaders;
mod simulation;
mod steps_in_flight;
mod vertex_target;

pub use simulation::GpuClothSimulation;
pub use vertex_target::{VertexLayout, VertexTarget};

//! Compute pipelines, what they bind, and how a step dispatches them.
//!
//! Every kernel shares bind group 0 (step parameters and particle state);
//! bind group 1 holds what that kernel alone reads, which keeps each group
//! under WebGPU's limit of eight storage buffers per stage.

mod bind_groups;
mod dispatches;
mod layouts;
mod pipelines;

pub use bind_groups::BoundBuffers;
pub use dispatches::Kernels;

use bind_groups::BindGroups;
use layouts::BindGroupLayouts;
use pipelines::Pipelines;

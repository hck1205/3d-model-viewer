//! CPU mirrors of the WGSL uniform structs in `shaders/bindings.wgsl`.
//!
//! Every struct is `#[repr(C)]` and laid out in 16-byte rows so the Rust and
//! WGSL layouts match without hidden padding.

mod frame;
mod material;
mod object;

pub use frame::{FrameBindings, FrameUniforms};
pub use material::MaterialUniforms;
pub use object::ObjectUniforms;

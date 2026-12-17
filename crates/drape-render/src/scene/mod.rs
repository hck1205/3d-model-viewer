//! The uploaded scene and how it is turned into draw calls each frame.

mod draw_list;
mod draw_recorder;
mod gpu_scene;

pub use draw_list::DrawList;
pub use draw_recorder::record_draws;
pub use gpu_scene::{GpuScene, SceneUploadContext};

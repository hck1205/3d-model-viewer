//! Translation of raw window input into viewer intentions.

mod keyboard;
mod mouse;

pub use keyboard::{ViewerCommand, command_for_key, pressed_key};
pub use mouse::{CameraGesture, MouseController};

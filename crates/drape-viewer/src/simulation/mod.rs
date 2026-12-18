//! Cloth draping inside the viewer: turning simulation state into frames.

mod backends;
mod cloth_playback;
mod cloth_solver;
mod cloth_vertices;
mod drape_demo;
mod drape_scene;
mod fabric_look;

pub use cloth_playback::ClothPlayback;
pub use cloth_solver::{ClothSolver, UnknownSolver};
pub use cloth_vertices::ClothVertices;
pub use drape_demo::{DemoGarment, DrapeDemo, UnknownGarment};
pub use drape_scene::DrapeScene;

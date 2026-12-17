//! Product-inspection cameras.

mod orbit;
mod projection;
mod smoothing;
mod turntable;
mod view;

pub use orbit::{OrbitCamera, OrbitLimits};
pub use projection::Projection;
pub use turntable::Turntable;
pub use view::CameraView;

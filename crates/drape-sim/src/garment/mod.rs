//! Garments: pattern pieces placed around a body and sewn together.

mod placement;
mod seam;
mod sewing;
mod sleeveless_top;

pub use placement::Placement;
pub use seam::{Seam, SeamEdge};
pub use sewing::{Garment, Piece, SewnGarment};
pub use sleeveless_top::sleeveless_top;

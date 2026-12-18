//! WGSL sources, one module per kernel.
//!
//! WGSL has no include mechanism, so the shared declarations are
//! concatenated in front of each kernel at compile time.

macro_rules! kernel {
    ($($file:literal),+) => {
        concat!(include_str!("common.wgsl"), $(include_str!($file)),+)
    };
}

pub const PREDICT: &str = kernel!("predict.wgsl");
pub const LINKS: &str = kernel!("batch.wgsl", "links.wgsl");
pub const STITCHES: &str = kernel!("batch.wgsl", "stitches.wgsl");
pub const CONTACTS: &str = kernel!("contacts.wgsl");
pub const SURFACE: &str = kernel!("surface.wgsl");
pub const MEASURE: &str = kernel!("measure.wgsl");

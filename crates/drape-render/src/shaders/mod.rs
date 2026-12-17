//! WGSL sources.
//!
//! The PBR shader is split by concern and concatenated at compile time,
//! since WGSL has no include mechanism. Order matters: later files use
//! declarations from earlier ones.

pub const PBR: &str = concat!(
    include_str!("bindings.wgsl"),
    include_str!("brdf.wgsl"),
    include_str!("normal_mapping.wgsl"),
    include_str!("lighting.wgsl"),
    include_str!("tonemap.wgsl"),
    include_str!("pbr.wgsl"),
);

pub const MIPMAP: &str = include_str!("mipmap.wgsl");

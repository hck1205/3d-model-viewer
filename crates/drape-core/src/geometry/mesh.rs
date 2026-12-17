use super::{Aabb, Vertex};
use crate::scene::MaterialBinding;

/// A single draw: one vertex/index buffer pair rendered with one material.
#[derive(Debug, Clone)]
pub struct Primitive {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub material: MaterialBinding,
    pub bounds: Aabb,
}

/// A named group of primitives, e.g. a garment piece with its trims.
#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub name: Option<String>,
    pub primitives: Vec<Primitive>,
}

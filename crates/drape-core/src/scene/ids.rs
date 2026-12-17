/// Index of a mesh within [`super::Scene::meshes`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MeshId(pub u32);

/// Index of a material within [`super::Scene::materials`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MaterialId(pub u32);

macro_rules! impl_index {
    ($($id:ty),*) => {$(
        impl $id {
            pub fn index(self) -> usize {
                self.0 as usize
            }
        }
    )*};
}

impl_index!(MeshId, MaterialId);

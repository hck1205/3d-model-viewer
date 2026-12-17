use super::UvTransform;

/// Index of a texture within [`crate::scene::Scene::textures`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TextureId(pub u32);

/// A texture as referenced by one material channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureSlot {
    pub texture: TextureId,
    pub uv_transform: UvTransform,
}

impl TextureSlot {
    pub fn new(texture: TextureId) -> Self {
        Self {
            texture,
            uv_transform: UvTransform::IDENTITY,
        }
    }
}

/// How texel values must be interpreted when sampled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorSpace {
    /// Perceptual colour data (base colour, emissive). Decoded to linear by the GPU.
    Srgb,
    /// Non-colour data (normals, roughness, occlusion). Sampled as-is.
    Linear,
}

/// Decoded, uncompressed RGBA8 image ready for upload.
#[derive(Clone)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub color_space: ColorSpace,
    pub rgba8: Vec<u8>,
}

impl std::fmt::Debug for Texture {
    // Pixel data is deliberately omitted: printing megabytes of bytes is never useful.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Texture")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("color_space", &self.color_space)
            .finish_non_exhaustive()
    }
}

use drape_core::material::UvTransform;

use super::texture_transform;

/// What the importer needs from any glTF texture reference.
///
/// glTF has three reference types (regular, normal and occlusion) that the
/// `gltf` crate models separately; this trait lets one code path convert
/// all of them.
pub trait TextureReference<'a> {
    fn texture(&self) -> gltf::Texture<'a>;
    fn uv_transform(&self) -> UvTransform;
}

impl<'a> TextureReference<'a> for gltf::texture::Info<'a> {
    fn texture(&self) -> gltf::Texture<'a> {
        gltf::texture::Info::texture(self)
    }

    fn uv_transform(&self) -> UvTransform {
        texture_transform::from_info(self)
    }
}

impl<'a> TextureReference<'a> for gltf::material::NormalTexture<'a> {
    fn texture(&self) -> gltf::Texture<'a> {
        gltf::material::NormalTexture::texture(self)
    }

    fn uv_transform(&self) -> UvTransform {
        texture_transform::from_extension_json(self.extension_value(texture_transform::EXTENSION_NAME))
    }
}

impl<'a> TextureReference<'a> for gltf::material::OcclusionTexture<'a> {
    fn texture(&self) -> gltf::Texture<'a> {
        gltf::material::OcclusionTexture::texture(self)
    }

    fn uv_transform(&self) -> UvTransform {
        texture_transform::from_extension_json(self.extension_value(texture_transform::EXTENSION_NAME))
    }
}

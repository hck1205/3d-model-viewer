use std::collections::HashMap;

use drape_core::material::{ColorSpace, Texture, TextureId};
use gltf::image::Format;

use crate::AssetError;
use crate::pixels::{ChannelLayout, SampleType, expand_to_rgba8};

/// Converts glTF images into Drape textures on demand, at most once per
/// (image, colour space) pair.
///
/// The colour space is decided by *how* a material uses an image, not by the
/// image itself, so the same file may legitimately become two GPU textures.
pub struct TextureRegistry<'a> {
    images: &'a [gltf::image::Data],
    ids: HashMap<(usize, ColorSpace), TextureId>,
    textures: Vec<Texture>,
}

impl<'a> TextureRegistry<'a> {
    pub fn new(images: &'a [gltf::image::Data]) -> Self {
        Self {
            images,
            ids: HashMap::new(),
            textures: Vec::new(),
        }
    }

    pub fn resolve(&mut self, texture: &gltf::Texture, color_space: ColorSpace) -> Result<TextureId, AssetError> {
        let image_index = texture.source().index();
        if let Some(&id) = self.ids.get(&(image_index, color_space)) {
            return Ok(id);
        }

        let converted = convert(image_index, &self.images[image_index], color_space)?;
        let id = TextureId(self.textures.len() as u32);
        self.textures.push(converted);
        self.ids.insert((image_index, color_space), id);
        Ok(id)
    }

    pub fn into_textures(self) -> Vec<Texture> {
        self.textures
    }
}

fn convert(image_index: usize, image: &gltf::image::Data, color_space: ColorSpace) -> Result<Texture, AssetError> {
    let layout = channel_layout(image.format).ok_or_else(|| AssetError::UnsupportedPixelFormat {
        image: image_index,
        format: format!("{:?}", image.format),
    })?;

    Ok(Texture {
        width: image.width,
        height: image.height,
        color_space,
        rgba8: expand_to_rgba8(&image.pixels, layout),
    })
}

fn channel_layout(format: Format) -> Option<ChannelLayout> {
    let (channels, sample) = match format {
        Format::R8 => (1, SampleType::U8),
        Format::R8G8 => (2, SampleType::U8),
        Format::R8G8B8 => (3, SampleType::U8),
        Format::R8G8B8A8 => (4, SampleType::U8),
        Format::R16 => (1, SampleType::U16),
        Format::R16G16 => (2, SampleType::U16),
        Format::R16G16B16 => (3, SampleType::U16),
        Format::R16G16B16A16 => (4, SampleType::U16),
        Format::R32G32B32FLOAT => (3, SampleType::F32),
        Format::R32G32B32A32FLOAT => (4, SampleType::F32),
        #[allow(unreachable_patterns)]
        _ => return None,
    };
    Some(ChannelLayout { channels, sample })
}

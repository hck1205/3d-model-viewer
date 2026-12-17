use super::ColorSpace;

/// The texture inputs of a material, in GPU binding order.
///
/// This is the single definition of which maps exist, how they are ordered
/// and how their texels are interpreted; importers and renderers derive
/// their behaviour from it instead of repeating the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureChannel {
    BaseColor,
    /// Green: roughness, blue: metalness (glTF convention).
    MetallicRoughness,
    Normal,
    Occlusion,
    Emissive,
}

impl TextureChannel {
    pub const ALL: [Self; 5] = [
        Self::BaseColor,
        Self::MetallicRoughness,
        Self::Normal,
        Self::Occlusion,
        Self::Emissive,
    ];
    pub const COUNT: usize = Self::ALL.len();

    /// Position in [`Self::ALL`] and in GPU binding order.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Colour maps hold perceptual sRGB values; data maps are linear.
    pub fn color_space(self) -> ColorSpace {
        match self {
            Self::BaseColor | Self::Emissive => ColorSpace::Srgb,
            Self::MetallicRoughness | Self::Normal | Self::Occlusion => ColorSpace::Linear,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_matches_position_in_all() {
        for (position, channel) in TextureChannel::ALL.iter().enumerate() {
            assert_eq!(channel.index(), position);
        }
    }

    #[test]
    fn only_colour_maps_are_srgb() {
        let srgb: Vec<_> = TextureChannel::ALL
            .into_iter()
            .filter(|channel| channel.color_space() == ColorSpace::Srgb)
            .collect();
        assert_eq!(srgb, [TextureChannel::BaseColor, TextureChannel::Emissive]);
    }
}

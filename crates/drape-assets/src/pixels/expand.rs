/// Storage type of a single channel sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleType {
    U8,
    U16,
    F32,
}

impl SampleType {
    fn size_in_bytes(self) -> usize {
        match self {
            Self::U8 => 1,
            Self::U16 => 2,
            Self::F32 => 4,
        }
    }

    /// Reads one little-endian sample and quantises it to 8 bits.
    fn read_as_u8(self, bytes: &[u8]) -> u8 {
        match self {
            Self::U8 => bytes[0],
            Self::U16 => (u16::from_le_bytes([bytes[0], bytes[1]]) >> 8) as u8,
            Self::F32 => {
                let value = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                (value.clamp(0.0, 1.0) * 255.0).round() as u8
            }
        }
    }
}

/// Channel count and sample type of a source image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelLayout {
    pub channels: usize,
    pub sample: SampleType,
}

/// Converts any 1–4 channel image into tightly packed RGBA8.
///
/// RGBA8 is the single format the renderer uploads, which keeps texture
/// creation branch-free. Single-channel images are replicated to RGB
/// (grey-scale), missing alpha becomes fully opaque.
pub fn expand_to_rgba8(pixels: &[u8], layout: ChannelLayout) -> Vec<u8> {
    let sample_size = layout.sample.size_in_bytes();
    let pixel_size = sample_size * layout.channels;
    let mut rgba = Vec::with_capacity(pixels.len() / pixel_size * 4);

    for pixel in pixels.chunks_exact(pixel_size) {
        let channel = |index: usize| layout.sample.read_as_u8(&pixel[index * sample_size..]);
        let texel = match layout.channels {
            1 => [channel(0), channel(0), channel(0), u8::MAX],
            2 => [channel(0), channel(1), 0, u8::MAX],
            3 => [channel(0), channel(1), channel(2), u8::MAX],
            _ => [channel(0), channel(1), channel(2), channel(3)],
        };
        rgba.extend_from_slice(&texel);
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn layout(channels: usize, sample: SampleType) -> ChannelLayout {
        ChannelLayout { channels, sample }
    }

    #[test]
    fn rgb8_gains_opaque_alpha() {
        let rgba = expand_to_rgba8(&[1, 2, 3, 4, 5, 6], layout(3, SampleType::U8));
        assert_eq!(rgba, [1, 2, 3, 255, 4, 5, 6, 255]);
    }

    #[test]
    fn grey_is_replicated_to_rgb() {
        assert_eq!(expand_to_rgba8(&[9], layout(1, SampleType::U8)), [9, 9, 9, 255]);
    }

    #[test]
    fn sixteen_bit_keeps_the_high_byte() {
        let rgba = expand_to_rgba8(&0xAB12u16.to_le_bytes(), layout(1, SampleType::U16));
        assert_eq!(rgba[0], 0xAB);
    }

    #[test]
    fn float_samples_are_clamped_and_quantised() {
        let pixels: Vec<u8> = [2.0f32, -1.0, 0.5, 1.0].iter().flat_map(|v| v.to_le_bytes()).collect();
        assert_eq!(expand_to_rgba8(&pixels, layout(4, SampleType::F32)), [255, 0, 128, 255]);
    }
}

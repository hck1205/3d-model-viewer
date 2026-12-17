use crate::lighting::StudioLighting;

/// User-tunable presentation settings.
#[derive(Debug, Clone)]
pub struct RenderSettings {
    /// Linear-space background colour.
    pub background: wgpu::Color,
    /// Multiplier applied before tone mapping (photographic exposure).
    pub exposure: f32,
    /// Requested MSAA sample count; lowered automatically if unsupported.
    pub msaa_samples: u32,
    pub lighting: StudioLighting,
}

impl Default for RenderSettings {
    /// A neutral light-grey studio backdrop, as used in product photography.
    fn default() -> Self {
        Self {
            background: wgpu::Color {
                r: 0.62,
                g: 0.62,
                b: 0.64,
                a: 1.0,
            },
            exposure: 1.0,
            msaa_samples: 4,
            lighting: StudioLighting::three_point(),
        }
    }
}

/// 1x1 textures bound in place of absent material maps. Each is chosen so
/// the shader math reduces to "use the factor only".
#[derive(Debug)]
pub struct FallbackTextures {
    pub white_srgb: wgpu::TextureView,
    pub white_linear: wgpu::TextureView,
    /// Tangent-space +Z: leaves the surface normal unchanged.
    pub flat_normal: wgpu::TextureView,
}

impl FallbackTextures {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self {
            white_srgb: create_solid(device, queue, [255; 4], wgpu::TextureFormat::Rgba8UnormSrgb),
            white_linear: create_solid(device, queue, [255; 4], wgpu::TextureFormat::Rgba8Unorm),
            flat_normal: create_solid(device, queue, [128, 128, 255, 255], wgpu::TextureFormat::Rgba8Unorm),
        }
    }
}

fn create_solid(device: &wgpu::Device, queue: &wgpu::Queue, rgba: [u8; 4], format: wgpu::TextureFormat) -> wgpu::TextureView {
    let size = wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("fallback texture"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(
        texture.as_image_copy(),
        &rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4),
            rows_per_image: Some(1),
        },
        size,
    );
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

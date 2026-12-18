use drape_core::material::{ColorSpace, Texture};

use super::mip_chain::mip_level_count;
use super::mipmap_generator::MipmapGenerator;

/// Uploads decoded textures and generates their mip chains.
#[derive(Debug)]
pub struct TextureUploader {
    mipmaps: MipmapGenerator,
}

impl TextureUploader {
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            mipmaps: MipmapGenerator::new(device),
        }
    }

    /// Uploads every texture with a single command submission.
    pub fn upload_all(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        textures: &[Texture],
    ) -> Vec<wgpu::TextureView> {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("texture upload"),
        });
        let views = textures
            .iter()
            .map(|texture| {
                let gpu_texture = upload_base_level(device, queue, texture);
                self.mipmaps.generate(device, &mut encoder, &gpu_texture);
                gpu_texture.create_view(&wgpu::TextureViewDescriptor::default())
            })
            .collect();
        queue.submit(std::iter::once(encoder.finish()));
        views
    }
}

fn texture_format(color_space: ColorSpace) -> wgpu::TextureFormat {
    match color_space {
        ColorSpace::Srgb => wgpu::TextureFormat::Rgba8UnormSrgb,
        ColorSpace::Linear => wgpu::TextureFormat::Rgba8Unorm,
    }
}

fn upload_base_level(device: &wgpu::Device, queue: &wgpu::Queue, texture: &Texture) -> wgpu::Texture {
    let size = wgpu::Extent3d {
        width: texture.width,
        height: texture.height,
        depth_or_array_layers: 1,
    };
    let gpu_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("material texture"),
        size,
        mip_level_count: mip_level_count(texture.width, texture.height),
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: texture_format(texture.color_space),
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(
        gpu_texture.as_image_copy(),
        &texture.rgba8,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4 * texture.width),
            rows_per_image: Some(texture.height),
        },
        size,
    );
    gpu_texture
}

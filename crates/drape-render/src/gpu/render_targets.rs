/// Depth format for reverse-Z: 32-bit float gives the best precision.
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Off-screen attachments sized to the surface: the multisampled colour
/// buffer (resolved into the swap chain) and the depth buffer.
#[derive(Debug)]
pub struct RenderTargets {
    msaa_color: Option<wgpu::TextureView>,
    depth: wgpu::TextureView,
    sample_count: u32,
}

impl RenderTargets {
    pub fn new(device: &wgpu::Device, color_format: wgpu::TextureFormat, size: (u32, u32), sample_count: u32) -> Self {
        let extent = wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        };
        let msaa_color = (sample_count > 1)
            .then(|| create_attachment(device, "msaa color", extent, color_format, sample_count));
        let depth = create_attachment(device, "depth", extent, DEPTH_FORMAT, sample_count);

        Self {
            msaa_color,
            depth,
            sample_count,
        }
    }

    pub fn sample_count(&self) -> u32 {
        self.sample_count
    }

    /// Depth attachment cleared to the far plane, which is 0.0 with reverse-Z.
    pub fn depth_attachment(&self) -> wgpu::RenderPassDepthStencilAttachment<'_> {
        wgpu::RenderPassDepthStencilAttachment {
            view: &self.depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(0.0),
                store: wgpu::StoreOp::Discard,
            }),
            stencil_ops: None,
        }
    }

    /// Colour attachment that renders (and resolves, with MSAA) into `output`.
    pub fn color_attachment<'a>(
        &'a self,
        output: &'a wgpu::TextureView,
        clear: wgpu::Color,
    ) -> wgpu::RenderPassColorAttachment<'a> {
        let (view, resolve_target) = match &self.msaa_color {
            Some(msaa) => (msaa, Some(output)),
            None => (output, None),
        };
        wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(clear),
                // The multisampled buffer is only needed until it is resolved.
                store: if resolve_target.is_some() {
                    wgpu::StoreOp::Discard
                } else {
                    wgpu::StoreOp::Store
                },
            },
        }
    }
}

fn create_attachment(
    device: &wgpu::Device,
    label: &str,
    size: wgpu::Extent3d,
    format: wgpu::TextureFormat,
    sample_count: u32,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

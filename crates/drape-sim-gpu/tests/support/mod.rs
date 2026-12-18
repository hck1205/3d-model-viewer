//! What the GPU tests and tools share: a windowless device and the
//! renderer's vertex layout.

use drape_sim_gpu::VertexLayout;

/// The renderer's vertex: position, normal, uv (eight 4-byte words).
pub const LAYOUT: VertexLayout = VertexLayout {
    stride: 8,
    position_offset: 0,
    normal_offset: 3,
};

/// The fastest adapter with a device on it, without any window; `None`
/// on a machine without a GPU.
pub fn headless_gpu() -> Option<(wgpu::Adapter, wgpu::Device, wgpu::Queue)> {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .ok()?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .ok()?;
        Some((adapter, device, queue))
    })
}

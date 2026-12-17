/// Failures that prevent rendering.
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("failed to create a drawing surface: {0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),

    #[error("no compatible GPU adapter: {0}")]
    RequestAdapter(#[from] wgpu::RequestAdapterError),

    #[error("failed to open the GPU device: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),

    #[error("the surface is not supported by the selected adapter")]
    UnsupportedSurface,

    #[error("the surface failed validation while acquiring a frame")]
    SurfaceValidation,
}

use drape_assets::AssetError;
use drape_render::RenderError;

/// Failures surfaced to front-ends.
#[derive(Debug, thiserror::Error)]
pub enum ViewerError {
    #[error(transparent)]
    Render(#[from] RenderError),

    #[error(transparent)]
    Asset(#[from] AssetError),

    #[error("colorway {index} does not exist ({available} available)")]
    UnknownColorway { index: u32, available: usize },
}

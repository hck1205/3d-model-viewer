/// Failures while importing an asset.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    #[error("failed to read glTF: {0}")]
    Gltf(#[from] gltf::Error),

    #[error("glTF contains no scene to display")]
    NoScene,

    #[error("primitive {primitive} of mesh {mesh} has no POSITION attribute")]
    MissingPositions { mesh: usize, primitive: usize },

    #[error("image {image} has unsupported pixel format {format}")]
    UnsupportedPixelFormat { image: usize, format: String },
}

use std::path::PathBuf;

use anyhow::bail;

/// Command-line arguments.
#[derive(Debug)]
pub struct ViewerArgs {
    pub model_path: PathBuf,
}

impl ViewerArgs {
    pub fn from_env() -> anyhow::Result<Self> {
        Self::parse(std::env::args().skip(1))
    }

    fn parse(mut args: impl Iterator<Item = String>) -> anyhow::Result<Self> {
        match (args.next(), args.next()) {
            (Some(path), None) => Ok(Self {
                model_path: PathBuf::from(path),
            }),
            _ => bail!("usage: drape-desktop <model.glb | model.gltf>"),
        }
    }

    pub fn window_title(&self) -> String {
        let file_name = self.model_path.file_name().unwrap_or_default().to_string_lossy();
        format!("Drape — {file_name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> anyhow::Result<ViewerArgs> {
        ViewerArgs::parse(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn single_path_is_accepted() {
        assert_eq!(parse(&["shirt.glb"]).unwrap().model_path, PathBuf::from("shirt.glb"));
    }

    #[test]
    fn missing_or_extra_arguments_are_rejected() {
        assert!(parse(&[]).is_err());
        assert!(parse(&["a.glb", "b.glb"]).is_err());
    }

    #[test]
    fn title_shows_the_file_name_only() {
        let args = parse(&["models/coat.glb"]).unwrap();
        assert_eq!(args.window_title(), "Drape — coat.glb");
    }
}

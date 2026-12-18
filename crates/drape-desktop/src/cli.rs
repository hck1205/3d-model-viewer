use std::path::PathBuf;

use anyhow::{Context, bail};
use drape_viewer::FabricPreset;

const USAGE: &str = "usage: drape-desktop <model.glb | model.gltf>\n       drape-desktop --drape [silk | cotton | denim]";

/// What the window shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// A garment file from disk.
    Model(PathBuf),
    /// A poncho of the given fabric dropping onto a mannequin.
    Drape(FabricPreset),
}

/// Command-line arguments.
#[derive(Debug)]
pub struct ViewerArgs {
    pub content: Content,
}

impl ViewerArgs {
    pub fn from_env() -> anyhow::Result<Self> {
        Self::parse(std::env::args().skip(1))
    }

    fn parse(mut args: impl Iterator<Item = String>) -> anyhow::Result<Self> {
        let content = match (args.next(), args.next(), args.next()) {
            (Some(flag), fabric, None) if flag == "--drape" => Content::Drape(parse_fabric(fabric)?),
            (Some(path), None, None) if !path.starts_with('-') => Content::Model(PathBuf::from(path)),
            _ => bail!(USAGE),
        };
        Ok(Self { content })
    }

    pub fn window_title(&self) -> String {
        match &self.content {
            Content::Model(path) => format!("Drape — {}", path.file_name().unwrap_or_default().to_string_lossy()),
            Content::Drape(_) => "Drape — draping".to_owned(),
        }
    }
}

fn parse_fabric(name: Option<String>) -> anyhow::Result<FabricPreset> {
    name.map_or(Ok(FabricPreset::Cotton), |name| name.parse().context(USAGE))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> anyhow::Result<ViewerArgs> {
        ViewerArgs::parse(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn single_path_is_accepted() {
        assert_eq!(parse(&["shirt.glb"]).unwrap().content, Content::Model(PathBuf::from("shirt.glb")));
    }

    #[test]
    fn missing_or_extra_arguments_are_rejected() {
        assert!(parse(&[]).is_err());
        assert!(parse(&["a.glb", "b.glb"]).is_err());
        assert!(parse(&["--drape", "silk", "extra"]).is_err());
    }

    #[test]
    fn unknown_flags_are_not_taken_for_paths() {
        assert!(parse(&["--help"]).is_err());
    }

    #[test]
    fn drape_defaults_to_cotton() {
        assert_eq!(parse(&["--drape"]).unwrap().content, Content::Drape(FabricPreset::Cotton));
    }

    #[test]
    fn drape_accepts_a_fabric_name() {
        assert_eq!(parse(&["--drape", "denim"]).unwrap().content, Content::Drape(FabricPreset::Denim));
        assert!(parse(&["--drape", "wool"]).is_err());
    }

    #[test]
    fn title_shows_the_file_name_only() {
        let args = parse(&["models/coat.glb"]).unwrap();
        assert_eq!(args.window_title(), "Drape — coat.glb");
    }
}

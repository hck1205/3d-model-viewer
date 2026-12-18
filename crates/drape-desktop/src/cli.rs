use std::path::PathBuf;

use anyhow::bail;
use drape_viewer::{DemoGarment, DrapeDemo, FabricPreset};

const USAGE: &str = "usage: drape-desktop <model.glb | model.gltf>
       drape-desktop --drape [top | poncho] [silk | cotton | denim]";

/// What the window shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// A garment file from disk.
    Model(PathBuf),
    /// A garment sewn and draped onto a mannequin.
    Drape(DrapeDemo),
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

    fn parse(args: impl Iterator<Item = String>) -> anyhow::Result<Self> {
        let args: Vec<String> = args.collect();
        let content = match args.as_slice() {
            [flag, options @ ..] if flag == "--drape" => Content::Drape(parse_drape(options)?),
            [path] if !path.starts_with('-') => Content::Model(PathBuf::from(path)),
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

/// Up to one garment and one fabric name, in either order.
fn parse_drape(options: &[String]) -> anyhow::Result<DrapeDemo> {
    let (mut garment, mut fabric) = (None, None);
    for option in options {
        match (option.parse::<DemoGarment>(), option.parse::<FabricPreset>()) {
            (Ok(named), _) if garment.is_none() => garment = Some(named),
            (_, Ok(named)) if fabric.is_none() => fabric = Some(named),
            _ => bail!("unexpected \"{option}\"\n{USAGE}"),
        }
    }
    let default = DrapeDemo::default();
    Ok(DrapeDemo::new(
        garment.unwrap_or(default.garment),
        fabric.unwrap_or(default.fabric),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> anyhow::Result<ViewerArgs> {
        ViewerArgs::parse(args.iter().map(|arg| arg.to_string()))
    }

    fn drape(args: &[&str]) -> DrapeDemo {
        match parse(args).unwrap().content {
            Content::Drape(demo) => demo,
            other => panic!("expected a drape demo, got {other:?}"),
        }
    }

    #[test]
    fn single_path_is_accepted() {
        assert_eq!(
            parse(&["shirt.glb"]).unwrap().content,
            Content::Model(PathBuf::from("shirt.glb"))
        );
    }

    #[test]
    fn missing_or_extra_arguments_are_rejected() {
        assert!(parse(&[]).is_err());
        assert!(parse(&["a.glb", "b.glb"]).is_err());
    }

    #[test]
    fn unknown_flags_are_not_taken_for_paths() {
        assert!(parse(&["--help"]).is_err());
    }

    #[test]
    fn drape_defaults_to_a_cotton_top() {
        assert_eq!(
            drape(&["--drape"]),
            DrapeDemo::new(DemoGarment::SleevelessTop, FabricPreset::Cotton)
        );
    }

    #[test]
    fn drape_takes_garment_and_fabric_in_either_order() {
        let expected = DrapeDemo::new(DemoGarment::SleevelessTop, FabricPreset::Denim);
        assert_eq!(drape(&["--drape", "top", "denim"]), expected);
        assert_eq!(drape(&["--drape", "denim", "top"]), expected);
        assert_eq!(drape(&["--drape", "silk"]).fabric, FabricPreset::Silk);
    }

    #[test]
    fn drape_rejects_unknown_or_repeated_options() {
        assert!(parse(&["--drape", "wool"]).is_err());
        assert!(parse(&["--drape", "silk", "denim"]).is_err());
        assert!(parse(&["--drape", "top", "poncho"]).is_err());
    }

    #[test]
    fn title_shows_the_file_name_only() {
        let args = parse(&["models/coat.glb"]).unwrap();
        assert_eq!(args.window_title(), "Drape — coat.glb");
    }
}

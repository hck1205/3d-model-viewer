use std::path::PathBuf;
use std::str::FromStr;

use anyhow::bail;
use drape_viewer::{ClothSolver, DemoGarment, DrapeDemo, FabricPreset};

const USAGE: &str = "usage: drape-desktop <model.glb | model.gltf>
       drape-desktop --drape [top | poncho] [silk | cotton | denim] [gpu | cpu]";

/// What the window shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// A garment file from disk.
    Model(PathBuf),
    /// A garment sewn and draped onto a mannequin by `solver`.
    Drape { demo: DrapeDemo, solver: ClothSolver },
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
            [flag, options @ ..] if flag == "--drape" => parse_drape(options)?,
            [path] if !path.starts_with('-') => Content::Model(PathBuf::from(path)),
            _ => bail!(USAGE),
        };
        Ok(Self { content })
    }

    pub fn window_title(&self) -> String {
        match &self.content {
            Content::Model(path) => format!("Drape — {}", path.file_name().unwrap_or_default().to_string_lossy()),
            Content::Drape { .. } => "Drape — draping".to_owned(),
        }
    }
}

/// Up to one garment, one fabric and one solver name, in any order.
fn parse_drape(options: &[String]) -> anyhow::Result<Content> {
    let mut garment: Option<DemoGarment> = None;
    let mut fabric: Option<FabricPreset> = None;
    let mut solver: Option<ClothSolver> = None;
    for option in options {
        let taken = take_once(&mut garment, option) || take_once(&mut fabric, option) || take_once(&mut solver, option);
        if !taken {
            bail!("unexpected \"{option}\"\n{USAGE}");
        }
    }
    let default = DrapeDemo::default();
    Ok(Content::Drape {
        demo: DrapeDemo::new(garment.unwrap_or(default.garment), fabric.unwrap_or(default.fabric)),
        solver: solver.unwrap_or_default(),
    })
}

/// Fills `slot` with `option` if it is still empty and `option` names a `T`.
fn take_once<T: FromStr>(slot: &mut Option<T>, option: &str) -> bool {
    if slot.is_some() {
        return false;
    }
    *slot = option.parse().ok();
    slot.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> anyhow::Result<ViewerArgs> {
        ViewerArgs::parse(args.iter().map(|arg| arg.to_string()))
    }

    fn drape(args: &[&str]) -> DrapeDemo {
        solved_drape(args).0
    }

    fn solved_drape(args: &[&str]) -> (DrapeDemo, ClothSolver) {
        match parse(args).unwrap().content {
            Content::Drape { demo, solver } => (demo, solver),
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
        assert!(parse(&["--drape", "gpu", "cpu"]).is_err());
    }

    #[test]
    fn drape_runs_on_the_gpu_unless_told_otherwise() {
        assert_eq!(solved_drape(&["--drape"]).1, ClothSolver::Gpu);
        assert_eq!(solved_drape(&["--drape", "cpu", "poncho"]).1, ClothSolver::Cpu);
    }

    #[test]
    fn title_shows_the_file_name_only() {
        let args = parse(&["models/coat.glb"]).unwrap();
        assert_eq!(args.window_title(), "Drape — coat.glb");
    }
}

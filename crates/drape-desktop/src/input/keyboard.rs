use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{Key, NamedKey};

/// Discrete actions triggered from the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewerCommand {
    FrameScene,
    NextColorway,
    ToggleTurntable,
    RestartDrape,
    NextFabric,
    NextGarment,
    SwitchClothSolver,
    Exit,
}

/// The key of a fresh press; releases and auto-repeats are ignored.
pub fn pressed_key(event: &KeyEvent) -> Option<&Key> {
    (event.state == ElementState::Pressed && !event.repeat).then_some(&event.logical_key)
}

/// Key bindings: F frame, C colorway, T turntable, R drape again,
/// N next fabric, G next garment, S switch GPU/CPU cloth solver, Esc quit.
pub fn command_for_key(key: &Key) -> Option<ViewerCommand> {
    match key {
        Key::Named(NamedKey::Escape) => Some(ViewerCommand::Exit),
        Key::Character(text) => match text.to_lowercase().as_str() {
            "f" => Some(ViewerCommand::FrameScene),
            "c" => Some(ViewerCommand::NextColorway),
            "t" => Some(ViewerCommand::ToggleTurntable),
            "r" => Some(ViewerCommand::RestartDrape),
            "n" => Some(ViewerCommand::NextFabric),
            "g" => Some(ViewerCommand::NextGarment),
            "s" => Some(ViewerCommand::SwitchClothSolver),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn character(text: &str) -> Key {
        Key::Character(text.into())
    }

    #[test]
    fn letters_map_regardless_of_case() {
        assert_eq!(command_for_key(&character("c")), Some(ViewerCommand::NextColorway));
        assert_eq!(command_for_key(&character("C")), Some(ViewerCommand::NextColorway));
    }

    #[test]
    fn draping_keys_restart_and_switch_fabric() {
        assert_eq!(command_for_key(&character("r")), Some(ViewerCommand::RestartDrape));
        assert_eq!(command_for_key(&character("N")), Some(ViewerCommand::NextFabric));
        assert_eq!(command_for_key(&character("g")), Some(ViewerCommand::NextGarment));
        assert_eq!(command_for_key(&character("s")), Some(ViewerCommand::SwitchClothSolver));
    }

    #[test]
    fn escape_exits() {
        assert_eq!(
            command_for_key(&Key::Named(NamedKey::Escape)),
            Some(ViewerCommand::Exit)
        );
    }

    #[test]
    fn unbound_keys_do_nothing() {
        assert_eq!(command_for_key(&character("z")), None);
    }
}

use glam::Vec2;
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, MouseScrollDelta};

/// A continuous camera manipulation, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraGesture {
    Orbit(Vec2),
    Pan(Vec2),
}

/// Tracks button state and cursor motion to produce camera gestures.
/// Left drag orbits; right or middle drag pans.
#[derive(Debug, Default)]
pub struct MouseController {
    orbiting: bool,
    panning: bool,
    last_position: Option<Vec2>,
}

impl MouseController {
    /// Pixels a trackpad must scroll to count as one wheel notch.
    const PIXELS_PER_SCROLL_STEP: f32 = 60.0;

    pub fn on_button(&mut self, button: MouseButton, state: ElementState) {
        let pressed = state == ElementState::Pressed;
        match button {
            MouseButton::Left => self.orbiting = pressed,
            MouseButton::Right | MouseButton::Middle => self.panning = pressed,
            _ => {}
        }
    }

    pub fn on_cursor_moved(&mut self, position: PhysicalPosition<f64>) -> Option<CameraGesture> {
        let position = Vec2::new(position.x as f32, position.y as f32);
        let delta = self.last_position.map(|last| position - last);
        self.last_position = Some(position);

        let delta = delta?;
        if self.orbiting {
            Some(CameraGesture::Orbit(delta))
        } else if self.panning {
            Some(CameraGesture::Pan(delta))
        } else {
            None
        }
    }

    pub fn on_cursor_left(&mut self) {
        self.last_position = None;
    }

    /// Zoom steps; positive means zoom in.
    pub fn scroll_steps(delta: MouseScrollDelta) -> f32 {
        match delta {
            MouseScrollDelta::LineDelta(_, lines) => lines,
            MouseScrollDelta::PixelDelta(pixels) => pixels.y as f32 / Self::PIXELS_PER_SCROLL_STEP,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f64, y: f64) -> PhysicalPosition<f64> {
        PhysicalPosition::new(x, y)
    }

    #[test]
    fn first_motion_only_records_the_position() {
        let mut mouse = MouseController::default();
        mouse.on_button(MouseButton::Left, ElementState::Pressed);
        assert_eq!(mouse.on_cursor_moved(at(10.0, 10.0)), None);
    }

    #[test]
    fn left_drag_orbits_by_the_cursor_delta() {
        let mut mouse = MouseController::default();
        mouse.on_cursor_moved(at(10.0, 10.0));
        mouse.on_button(MouseButton::Left, ElementState::Pressed);
        assert_eq!(
            mouse.on_cursor_moved(at(13.0, 6.0)),
            Some(CameraGesture::Orbit(Vec2::new(3.0, -4.0)))
        );
    }

    #[test]
    fn right_drag_pans() {
        let mut mouse = MouseController::default();
        mouse.on_cursor_moved(at(0.0, 0.0));
        mouse.on_button(MouseButton::Right, ElementState::Pressed);
        assert!(matches!(
            mouse.on_cursor_moved(at(1.0, 0.0)),
            Some(CameraGesture::Pan(_))
        ));
    }

    #[test]
    fn motion_without_buttons_does_nothing() {
        let mut mouse = MouseController::default();
        mouse.on_cursor_moved(at(0.0, 0.0));
        assert_eq!(mouse.on_cursor_moved(at(5.0, 5.0)), None);
    }
}

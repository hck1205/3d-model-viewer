use std::sync::Arc;

use anyhow::Context;
use drape_core::scene::Scene;
use drape_viewer::{GarmentViewer, RenderSettings};
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use crate::clock::MonotonicClock;
use crate::input::{CameraGesture, MouseController, ViewerCommand, command_for_key, pressed_key};

/// A window showing one garment.
#[derive(Debug)]
pub struct ViewerSession {
    window: Arc<Window>,
    viewer: GarmentViewer,
    mouse: MouseController,
    clock: MonotonicClock,
    base_title: String,
}

impl ViewerSession {
    pub fn start(event_loop: &ActiveEventLoop, scene: Scene, title: &str) -> anyhow::Result<Self> {
        let attributes = Window::default_attributes().with_title(title);
        let window = Arc::new(event_loop.create_window(attributes).context("creating the window")?);
        let size = window.inner_size();

        let mut viewer = pollster::block_on(GarmentViewer::new(
            window.clone(),
            (size.width, size.height),
            RenderSettings::default(),
        ))?;
        viewer.load_scene(scene);
        window.request_redraw();

        Ok(Self {
            window,
            viewer,
            mouse: MouseController::default(),
            clock: MonotonicClock::start(),
            base_title: title.to_owned(),
        })
    }

    pub fn handle_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) -> anyhow::Result<()> {
        match event {
            WindowEvent::RedrawRequested => return self.draw_frame(),
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::MouseInput { state, button, .. } => self.mouse.on_button(button, state),
            WindowEvent::CursorLeft { .. } => self.mouse.on_cursor_left(),
            WindowEvent::Resized(size) => self.changed(|viewer| viewer.resize(size.width, size.height)),
            WindowEvent::MouseWheel { delta, .. } => {
                self.changed(|viewer| viewer.zoom(MouseController::scroll_steps(delta)));
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(gesture) = self.mouse.on_cursor_moved(position) {
                    self.changed(|viewer| apply_gesture(viewer, gesture));
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(command) = pressed_key(&event).and_then(command_for_key) {
                    self.execute(event_loop, command);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn draw_frame(&mut self) -> anyhow::Result<()> {
        self.window.pre_present_notify();
        if self.viewer.render(self.clock.now_seconds())? {
            self.window.request_redraw();
        }
        Ok(())
    }

    /// Applies a change to the viewer and schedules a frame to show it.
    fn changed(&mut self, change: impl FnOnce(&mut GarmentViewer)) {
        change(&mut self.viewer);
        self.window.request_redraw();
    }

    fn execute(&mut self, event_loop: &ActiveEventLoop, command: ViewerCommand) {
        match command {
            ViewerCommand::FrameScene => self.changed(GarmentViewer::frame_garment),
            ViewerCommand::ToggleTurntable => self.changed(|viewer| viewer.set_turntable(!viewer.turntable_enabled())),
            ViewerCommand::NextColorway => {
                self.changed(GarmentViewer::cycle_colorway);
                self.show_colorway_in_title();
            }
            ViewerCommand::Exit => event_loop.exit(),
        }
    }

    fn show_colorway_in_title(&self) {
        let colorway = self.viewer.active_colorway_name().unwrap_or("default");
        log::info!("colorway: {colorway}");
        self.window.set_title(&format!("{} — {colorway}", self.base_title));
    }
}

fn apply_gesture(viewer: &mut GarmentViewer, gesture: CameraGesture) {
    match gesture {
        CameraGesture::Orbit(pixels) => viewer.orbit(pixels),
        CameraGesture::Pan(pixels) => viewer.pan(pixels),
    }
}

use std::sync::Arc;

use anyhow::Context;
use drape_core::scene::Scene;
use drape_viewer::{ClothSolver, DrapeDemo, GarmentViewer, RenderSettings};
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use crate::clock::MonotonicClock;
use crate::input::{CameraGesture, MouseController, ViewerCommand, command_for_key, pressed_key};

/// What a session shows first.
#[derive(Debug)]
pub enum Startup {
    Garment(Scene),
    Drape { demo: DrapeDemo, solver: ClothSolver },
}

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
    pub fn start(event_loop: &ActiveEventLoop, startup: Startup, title: &str) -> anyhow::Result<Self> {
        let attributes = Window::default_attributes().with_title(title);
        let window = Arc::new(event_loop.create_window(attributes).context("creating the window")?);
        let size = window.inner_size();

        let viewer = pollster::block_on(GarmentViewer::new(
            window.clone(),
            (size.width, size.height),
            RenderSettings::default(),
        ))?;
        window.request_redraw();

        let mut session = Self {
            window,
            viewer,
            mouse: MouseController::default(),
            clock: MonotonicClock::start(),
            base_title: title.to_owned(),
        };
        match startup {
            Startup::Garment(scene) => session.viewer.load_scene(scene),
            Startup::Drape { demo, solver } => {
                session.viewer.set_cloth_solver(solver);
                session.drape(demo);
            }
        }
        Ok(session)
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
                self.show_in_title("colorway", self.viewer.active_colorway_name().unwrap_or("default"));
            }
            ViewerCommand::RestartDrape => self.changed(GarmentViewer::restart_drape),
            ViewerCommand::NextFabric => self.redrape(DrapeDemo::with_next_fabric),
            ViewerCommand::NextGarment => self.redrape(DrapeDemo::with_next_garment),
            ViewerCommand::SwitchClothSolver => self.switch_cloth_solver(),
            ViewerCommand::Exit => event_loop.exit(),
        }
    }

    fn drape(&mut self, demo: DrapeDemo) {
        self.changed(|viewer| viewer.load_drape_demo(demo));
        self.show_drape_in_title(demo);
    }

    /// Moves cloth simulation to the other solver, restarting the drape.
    fn switch_cloth_solver(&mut self) {
        self.changed(|viewer| viewer.set_cloth_solver(viewer.cloth_solver().other()));
        if let Some(demo) = self.viewer.drape_demo() {
            self.show_drape_in_title(demo);
        }
    }

    fn show_drape_in_title(&self, demo: DrapeDemo) {
        self.show_in_title("draping", &format!("{demo} ({})", self.viewer.cloth_solver()));
    }

    /// Replaces the drape demo being shown, if any, with `change(demo)`.
    fn redrape(&mut self, change: fn(DrapeDemo) -> DrapeDemo) {
        if let Some(demo) = self.viewer.drape_demo() {
            self.drape(change(demo));
        }
    }

    /// Logs a state change and appends its `value` to the window title.
    fn show_in_title(&self, what: &str, value: &str) {
        log::info!("{what}: {value}");
        self.window.set_title(&format!("{} — {value}", self.base_title));
    }
}

fn apply_gesture(viewer: &mut GarmentViewer, gesture: CameraGesture) {
    match gesture {
        CameraGesture::Orbit(pixels) => viewer.orbit(pixels),
        CameraGesture::Pan(pixels) => viewer.pan(pixels),
    }
}

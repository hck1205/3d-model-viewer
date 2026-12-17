use std::sync::Arc;

use anyhow::Context;
use drape_core::camera::{OrbitCamera, Projection};
use drape_core::scene::{ColorwayId, Scene};
use drape_render::{RenderSettings, Renderer};
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use crate::clock::FrameClock;
use crate::input::{CameraGesture, MouseController, ViewerCommand, command_for_key};

/// A window showing one garment, with its camera and colorway state.
#[derive(Debug)]
pub struct ViewerSession {
    window: Arc<Window>,
    renderer: Renderer,
    camera: OrbitCamera,
    mouse: MouseController,
    clock: FrameClock,
    scene: Scene,
    colorway: Option<ColorwayId>,
    base_title: String,
}

impl ViewerSession {
    pub fn start(event_loop: &ActiveEventLoop, scene: Scene, title: &str) -> anyhow::Result<Self> {
        let attributes = Window::default_attributes().with_title(title);
        let window = Arc::new(event_loop.create_window(attributes).context("creating the window")?);
        let size = window.inner_size();

        let mut renderer = pollster::block_on(Renderer::new(
            window.clone(),
            (size.width, size.height),
            RenderSettings::default(),
        ))?;
        renderer.load_scene(&scene);

        let mut camera = OrbitCamera::new(Projection::default());
        camera.frame(&scene.bounds());

        Ok(Self {
            window,
            renderer,
            camera,
            mouse: MouseController::default(),
            clock: FrameClock::new(),
            scene,
            colorway: None,
            base_title: title.to_owned(),
        })
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn handle_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) -> anyhow::Result<()> {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => self.renderer.resize(size.width, size.height),
            WindowEvent::RedrawRequested => self.draw_frame()?,
            WindowEvent::MouseInput { state, button, .. } => self.mouse.on_button(button, state),
            WindowEvent::CursorLeft { .. } => self.mouse.on_cursor_left(),
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(gesture) = self.mouse.on_cursor_moved(position) {
                    self.apply_gesture(gesture);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => self.camera.zoom(MouseController::scroll_steps(delta)),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        logical_key,
                        state: ElementState::Pressed,
                        repeat: false,
                        ..
                    },
                ..
            } => {
                if let Some(command) = command_for_key(&logical_key) {
                    self.execute(event_loop, command);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn draw_frame(&mut self) -> anyhow::Result<()> {
        self.camera.update(self.clock.tick());
        let view = self.camera.view(self.renderer.aspect_ratio());
        self.window.pre_present_notify();
        self.renderer.render(&view)?;
        Ok(())
    }

    fn apply_gesture(&mut self, gesture: CameraGesture) {
        let viewport_height = self.window.inner_size().height as f32;
        match gesture {
            CameraGesture::Orbit(pixels) => self.camera.orbit_by_pixels(pixels, viewport_height),
            CameraGesture::Pan(pixels) => self.camera.pan_by_pixels(pixels, viewport_height),
        }
    }

    fn execute(&mut self, event_loop: &ActiveEventLoop, command: ViewerCommand) {
        match command {
            ViewerCommand::FrameScene => self.camera.frame(&self.scene.bounds()),
            ViewerCommand::NextColorway => self.cycle_colorway(),
            ViewerCommand::ToggleTurntable => self.camera.turntable.toggle(),
            ViewerCommand::Exit => event_loop.exit(),
        }
    }

    fn cycle_colorway(&mut self) {
        self.colorway = self.scene.next_colorway(self.colorway);
        self.renderer.set_colorway(self.colorway);

        let colorway_name = self
            .colorway
            .and_then(|id| self.scene.colorway_name(id))
            .unwrap_or("default");
        log::info!("colorway: {colorway_name}");
        self.window.set_title(&format!("{} — {colorway_name}", self.base_title));
    }
}

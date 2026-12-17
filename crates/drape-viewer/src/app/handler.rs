use drape_core::scene::Scene;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use super::session::ViewerSession;

/// winit application: creates the session once the platform allows a window,
/// then routes events to it.
#[derive(Debug)]
pub struct ViewerApp {
    pending_scene: Option<Scene>,
    title: String,
    session: Option<ViewerSession>,
    error: Option<anyhow::Error>,
}

impl ViewerApp {
    pub fn new(scene: Scene, title: String) -> Self {
        Self {
            pending_scene: Some(scene),
            title,
            session: None,
            error: None,
        }
    }

    /// The error that stopped the viewer, if any.
    pub fn into_result(self) -> anyhow::Result<()> {
        self.error.map_or(Ok(()), Err)
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: anyhow::Error) {
        log::error!("{error:#}");
        self.error = Some(error);
        event_loop.exit();
    }
}

impl ApplicationHandler for ViewerApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let Some(scene) = self.pending_scene.take() else {
            return;
        };
        match ViewerSession::start(event_loop, scene, &self.title) {
            Ok(session) => self.session = Some(session),
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(error) = session.handle_event(event_loop, event) {
            self.fail(event_loop, error);
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(session) = &self.session {
            session.request_redraw();
        }
    }
}

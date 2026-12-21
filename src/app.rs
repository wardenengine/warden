use std::sync::Arc;

use anyhow::Result;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, KeyCode, KeyLocation, PhysicalKey, SmolStr},
    window::{Window, WindowId},
};

use crate::{engine::time::Delta, game::Game, graphics::gfx::Gfx};

pub struct App {
    window: Option<Arc<Window>>,
    gfx: Option<Gfx>,
    game: Game,
    delta: Delta,
}
impl Default for App {
    fn default() -> Self {
        Self {
            window: None,
            gfx: None,
            game: Game::new(),
            delta: Delta::new(),
        }
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attrs = Window::default_attributes().with_title("Warden Engine");
        let window = Arc::new(event_loop.create_window(attrs).unwrap());
        self.gfx = Some(Gfx::new(window.clone()).expect("Failed to initialize Gfx"));

        if let Some(gfx) = &mut self.gfx {
            self.game.init(gfx);
        }

        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(KeyCode::KeyW),
                        location: KeyLocation::Left,
                        state: ElementState::Pressed,
                        ..
                    },
                ..
            } => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gfx) = &mut self.gfx {
                    gfx.resize(size.width, size.height);
                }
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(gfx) = &mut self.gfx {
                    let delta_time = self.delta.update();

                    self.game.update(delta_time);
                    gfx.render(&self.game.transform);
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

pub fn window_start() -> Result<()> {
    env_logger::init();
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::default();
    event_loop.run_app(&mut app)?;
    Ok(())
}

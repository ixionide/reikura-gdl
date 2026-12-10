use std::{ops::DerefMut, path::PathBuf, sync::Arc};

use anyhow::anyhow;
use reikura_gdl::{
    Button as VmButton, Key as VmKey, Manifest, Vm, WindowEvent as VmWindowEvent,
    graphic::{self},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{KeyEvent, StartCause, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{Key, NamedKey},
    window::{Window, WindowAttributes, WindowId},
};

use crate::{Framebuffer, Viewport};

pub struct ReikuraContext {
    pub window: Arc<dyn Window>,
    pub fb: Framebuffer,
    pub vm: Vm,
}

pub struct ReikuraApp {
    manifest: Manifest,
    viewport: Viewport,
    context: Option<ReikuraContext>,
    request_redraw: bool,
}

impl ReikuraApp {
    pub fn new(app_path: PathBuf) -> anyhow::Result<Self> {
        let suf_ext = |path: &PathBuf| {
            let ext = path.extension();
            ext.is_some_and(|ext| ext.eq_ignore_ascii_case("suf"))
        };

        let suf_path = app_path
            .read_dir()?
            .filter_map(Result::ok)
            .map(|it| it.path())
            .filter(|it| it.is_file())
            .find(suf_ext)
            .ok_or(anyhow!("no .suf found"))?;

        let manifest = Manifest::parse(suf_path)?;
        let (w, h) = manifest.view_size;

        Ok(Self {
            manifest,
            viewport: Viewport::new(w, h),
            context: None,
            request_redraw: true,
        })
    }

    pub fn window_attributes(&self) -> WindowAttributes {
        let (w, h) = self.manifest.view_size;

        WindowAttributes::default()
            .with_title(&self.manifest.title)
            .with_surface_size(PhysicalSize::new(w, h))
    }
}

impl ApplicationHandler for ReikuraApp {
    fn new_events(&mut self, event_loop: &dyn ActiveEventLoop, cause: StartCause) {
        if cause == StartCause::Init {
            let attr = self.window_attributes();
            let display_handle = event_loop.owned_display_handle();
            let window: Arc<dyn Window> = event_loop
                .create_window(attr)
                .expect("failed to create window")
                .into();
            let vm = Vm::new(self.manifest.clone()).expect("failed to start vm");
            let fb = Framebuffer::new(display_handle).expect("failed to create framebuffer");

            window.set_visible(true);
            window.request_redraw();

            self.context = Some(ReikuraContext { window, fb, vm })
        }
    }

    fn can_create_surfaces(&mut self, _event_loop: &dyn ActiveEventLoop) {
        let Some(ctx) = &mut self.context else {
            return;
        };

        ctx.fb.create_surface(Arc::clone(&ctx.window)).unwrap();
    }

    fn destroy_surfaces(&mut self, _event_loop: &dyn ActiveEventLoop) {
        let Some(ctx) = &mut self.context else {
            return;
        };

        ctx.fb.destroy_surface();
    }

    fn window_event(
        &mut self,
        event_loop: &dyn ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(ctx) = &mut self.context else {
            return;
        };

        let ReikuraContext {
            window,
            fb: framebuffer,
            vm,
        } = ctx;

        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => vm.handle_window_event(VmWindowEvent::Close),
            WindowEvent::RedrawRequested => {
                if vm.should_exit() {
                    event_loop.exit();
                }

                if vm.gfx.request_redraw || self.request_redraw {
                    // let redraw_timer = std::time::Instant::now();

                    let surface = framebuffer.get_surface().unwrap();
                    let mut surface_buffer = surface.buffer_mut().unwrap();
                    let (width, height) = window.surface_size().into();
                    let mut surface_image =
                        graphic::Image::from_buffer(width, height, surface_buffer.deref_mut())
                            .unwrap();

                    surface_image.clear(graphic::color::BLACK);
                    graphic::blit::copy_scaled(
                        &vm.gfx.display,
                        &mut surface_image,
                        self.viewport.blit_param,
                    );

                    surface_buffer.present().unwrap();
                    vm.gfx.request_redraw = false;
                    self.request_redraw = false;

                    // dbg!(redraw_timer.elapsed());
                }

                vm.update().unwrap();
                window.request_redraw();
            }
            WindowEvent::SurfaceResized(size) => {
                if size.width & size.height == 0 {
                    return;
                }

                framebuffer.resize_surface(size).unwrap();
                self.viewport = Viewport::letterbox(size.into(), self.manifest.view_size);
                self.request_redraw = true;
                window.request_redraw();
            }
            WindowEvent::PointerButton {
                state,
                position,
                button,
                ..
            } => {
                let (x, y) = self
                    .viewport
                    .map_position(self.manifest.view_size, position.into());
                vm.handle_window_event(VmWindowEvent::CursorMove { x, y });

                match button {
                    winit::event::ButtonSource::Mouse(mouse_button) => {
                        use winit::event::MouseButton::*;

                        let down = state.is_pressed();
                        let button = match mouse_button {
                            Left => VmButton::Left,
                            Right => VmButton::Right,
                            _ => return,
                        };

                        vm.handle_window_event(VmWindowEvent::Button { button, down });
                    }
                    winit::event::ButtonSource::Touch { .. } => todo!(),
                    _ => (),
                };
            }
            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    logical_key, state, ..
                },
                ..
            } => {
                if let Some(key) = map_key_input(&logical_key) {
                    vm.handle_window_event(VmWindowEvent::Key {
                        key,
                        down: state.is_pressed(),
                    });
                }
            }
            WindowEvent::PointerEntered { position, .. }
            | WindowEvent::PointerMoved { position, .. } => {
                let (x, y) = self
                    .viewport
                    .map_position(self.manifest.view_size, position.into());
                vm.handle_window_event(VmWindowEvent::CursorMove { x, y });
            }
            WindowEvent::PointerLeft { .. } => {
                vm.handle_window_event(VmWindowEvent::CursorLeave);
            }
            WindowEvent::Focused(focused) => {
                vm.handle_window_event(VmWindowEvent::Focused(focused));
            }
            _ => (),
        }
    }
}

fn map_key_input(key: &Key) -> Option<VmKey> {
    match key {
        Key::Named(NamedKey::ArrowUp) => Some(VmKey::Up),
        Key::Named(NamedKey::ArrowDown) => Some(VmKey::Down),
        Key::Named(NamedKey::ArrowLeft) => Some(VmKey::Left),
        Key::Named(NamedKey::ArrowRight) => Some(VmKey::Right),
        Key::Named(NamedKey::Enter) => Some(VmKey::Enter),
        Key::Named(NamedKey::Escape) => Some(VmKey::Escape),
        Key::Named(NamedKey::Control) => Some(VmKey::Ctrl),
        Key::Named(NamedKey::Shift) => Some(VmKey::Shift),
        _ => None,
    }
}

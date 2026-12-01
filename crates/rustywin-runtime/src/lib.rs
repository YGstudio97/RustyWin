//! Native event loop and application lifecycle for RustyWin.

use std::{collections::HashMap, num::NonZeroU32, sync::Arc};

use font8x8::{BASIC_FONTS, UnicodeFonts};
use rustywin_core::{RustyWinError, WindowId};
use rustywin_events::ApplicationEvent;
use rustywin_ui::{Button, Ui};
use rustywin_window::{Window, WindowIcon};
use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    window::{Window as NativeWindow, WindowId as NativeWindowId},
};

/// Owns application windows and runs their native event loop.
pub struct Application {
    windows: Vec<Window>,
    buttons: Vec<Button>,
    event_handler: Option<Box<dyn FnMut(WindowId, ApplicationEvent)>>,
}

impl Application {
    /// Creates an application with no windows.
    pub fn new() -> Self {
        Self {
            windows: Vec::new(),
            buttons: Vec::new(),
            event_handler: None,
        }
    }

    /// Adds a window that will be created when the application starts.
    pub fn add_window(&mut self, window: Window) -> WindowId {
        let id = WindowId::from_raw(self.windows.len() as u64);
        self.windows.push(window);
        id
    }

    /// Adds a window using a title and logical pixel dimensions.
    pub fn new_window(&mut self, title: impl Into<String>, width: u32, height: u32) -> WindowId {
        self.add_window(Window::new(title).size(width, height))
    }

    /// Adds a window with a previously loaded native icon.
    pub fn new_window_with_icon(
        &mut self,
        title: impl Into<String>,
        icon: WindowIcon,
        width: u32,
        height: u32,
    ) -> WindowId {
        self.add_window(Window::new(title).size(width, height).icon(icon))
    }

    /// PascalCase compatibility alias for [`Application::new_window`].
    #[allow(non_snake_case)]
    pub fn NewWindow(
        &mut self,
        title: impl Into<String>,
        icon: WindowIcon,
        width: u32,
        height: u32,
    ) -> WindowId {
        self.new_window_with_icon(title, icon, width, height)
    }

    /// PascalCase compatibility alias for [`Application::new_window`].
    #[allow(non_snake_case)]
    pub fn NewWindowWithoutIcon(
        &mut self,
        title: impl Into<String>,
        width: u32,
        height: u32,
    ) -> WindowId {
        self.new_window(title, width, height)
    }

    /// Registers a callback for window lifecycle and basic interaction events.
    pub fn on_event(
        &mut self,
        handler: impl FnMut(WindowId, ApplicationEvent) + 'static,
    ) -> &mut Self {
        self.event_handler = Some(Box::new(handler));
        self
    }

    /// Adds buttons to every application window.
    pub fn ui(&mut self, build: impl FnOnce(&mut Ui<'_>)) -> &mut Self {
        build(&mut Ui::new(&mut self.buttons));
        self
    }

    /// Creates configured native windows and runs until all windows close.
    pub fn run(self) -> Result<(), RustyWinError> {
        let event_loop = EventLoop::new()
            .map_err(|error| RustyWinError::new(format!("failed to create event loop: {error}")))?;
        event_loop.set_control_flow(ControlFlow::Wait);

        let mut runner = Runner {
            configs: self.windows,
            buttons: self.buttons,
            windows: HashMap::new(),
            surfaces: HashMap::new(),
            context: None,
            cursor: HashMap::new(),
            event_handler: self.event_handler,
            next_id: 0,
            started: false,
            error: None,
        };
        event_loop.run_app(&mut runner).map_err(|error| {
            RustyWinError::new(format!("application event loop failed: {error}"))
        })?;

        runner.error.map_or(Ok(()), Err)
    }

    /// PascalCase compatibility alias for [`Application::run`].
    #[allow(non_snake_case)]
    pub fn Run(self) -> Result<(), RustyWinError> {
        self.run()
    }
}

impl Default for Application {
    fn default() -> Self {
        Self::new()
    }
}

struct Runner {
    configs: Vec<Window>,
    buttons: Vec<Button>,
    surfaces: HashMap<NativeWindowId, Surface<OwnedDisplayHandle, Arc<NativeWindow>>>,
    context: Option<Context<OwnedDisplayHandle>>,
    windows: HashMap<NativeWindowId, (WindowId, Arc<NativeWindow>)>,
    cursor: HashMap<NativeWindowId, (f64, f64)>,
    event_handler: Option<Box<dyn FnMut(WindowId, ApplicationEvent)>>,
    next_id: u64,
    started: bool,
    error: Option<RustyWinError>,
}

impl Runner {
    fn emit(&mut self, id: WindowId, event: ApplicationEvent) {
        if let Some(handler) = &mut self.event_handler {
            handler(id, event);
        }
    }
}

impl ApplicationHandler for Runner {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.started {
            return;
        }
        self.started = true;

        let context = match Context::new(event_loop.owned_display_handle()) {
            Ok(context) => context,
            Err(error) => {
                self.error = Some(RustyWinError::new(format!(
                    "failed to initialize renderer: {error}"
                )));
                event_loop.exit();
                return;
            }
        };

        for config in std::mem::take(&mut self.configs) {
            let id = WindowId::from_raw(self.next_id);
            self.next_id += 1;
            match event_loop.create_window(config.native_attributes()) {
                Ok(window) => {
                    let window = Arc::new(window);
                    match Surface::new(&context, Arc::clone(&window)) {
                        Ok(surface) => {
                            self.surfaces.insert(window.id(), surface);
                        }
                        Err(error) => {
                            self.error = Some(RustyWinError::new(format!(
                                "failed to initialize window renderer: {error}"
                            )));
                            event_loop.exit();
                            return;
                        }
                    }
                    self.windows.insert(window.id(), (id, Arc::clone(&window)));
                    window.request_redraw();
                    self.emit(id, ApplicationEvent::WindowCreated);
                }
                Err(error) => {
                    self.error = Some(RustyWinError::new(format!(
                        "failed to create window {:?}: {error}",
                        config.title()
                    )));
                    event_loop.exit();
                    return;
                }
            }
        }
        self.context = Some(context);

        if self.windows.is_empty() {
            event_loop.exit();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        native_id: NativeWindowId,
        event: WindowEvent,
    ) {
        let Some((id, window)) = self.windows.get(&native_id) else {
            return;
        };
        let id = *id;
        let mut click = None;
        if let WindowEvent::CursorMoved { position, .. } = &event {
            self.cursor.insert(native_id, (position.x, position.y));
            window.request_redraw();
        }
        if let WindowEvent::MouseInput {
            state: ElementState::Pressed,
            button: MouseButton::Left,
            ..
        } = &event
        {
            if let Some(&(x, y)) = self.cursor.get(&native_id) {
                let size = window.inner_size();
                click = hit_button(&self.buttons, size.width, size.height, x, y);
            }
        }
        let close_requested = matches!(&event, WindowEvent::CloseRequested);
        let redraw = matches!(
            &event,
            WindowEvent::RedrawRequested | WindowEvent::Resized(_)
        );
        if redraw {
            if let (Some((_, window)), Some(surface)) = (
                self.windows.get(&native_id),
                self.surfaces.get_mut(&native_id),
            ) {
                if let Err(error) = draw(
                    surface,
                    window,
                    &self.buttons,
                    self.cursor.get(&native_id).copied(),
                ) {
                    self.error = Some(RustyWinError::new(format!(
                        "failed to draw window: {error}"
                    )));
                    event_loop.exit();
                    return;
                }
            }
        }
        let app_event = match event {
            WindowEvent::CloseRequested => Some(ApplicationEvent::CloseRequested),
            WindowEvent::Resized(size) => Some(ApplicationEvent::Resized {
                width: size.width,
                height: size.height,
            }),
            WindowEvent::Focused(focused) => Some(ApplicationEvent::Focused(focused)),
            WindowEvent::RedrawRequested => Some(ApplicationEvent::RedrawRequested),
            _ => None,
        };

        if let Some(app_event) = app_event {
            self.emit(id, app_event);
        }

        if close_requested {
            self.surfaces.remove(&native_id);
            self.cursor.remove(&native_id);
            self.windows.remove(&native_id);
            if self.windows.is_empty() {
                event_loop.exit();
            }
        }
        if let Some(index) = click {
            if let Some(button) = self.buttons.get_mut(index) {
                button.activate();
            }
            self.emit(id, ApplicationEvent::ButtonClicked { index });
        }
    }
}

fn button_rect(index: usize, width: u32, height: u32) -> (usize, usize, usize, usize) {
    let margin = 24usize;
    let x = margin.min(width as usize);
    let y = margin
        .saturating_add(index.saturating_mul(60))
        .min(height as usize);
    let w = 180usize.min((width as usize).saturating_sub(x + margin));
    let h = 44usize.min((height as usize).saturating_sub(y));
    (x, y, w, h)
}

fn hit_button(buttons: &[Button], width: u32, height: u32, x: f64, y: f64) -> Option<usize> {
    buttons.iter().enumerate().find_map(|(index, _)| {
        let (left, top, w, h) = button_rect(index, width, height);
        (x >= left as f64 && x < (left + w) as f64 && y >= top as f64 && y < (top + h) as f64)
            .then_some(index)
    })
}

fn draw(
    surface: &mut Surface<OwnedDisplayHandle, Arc<NativeWindow>>,
    window: &NativeWindow,
    buttons: &[Button],
    cursor: Option<(f64, f64)>,
) -> Result<(), String> {
    let size = window.inner_size();
    let (Some(width), Some(height)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
    else {
        return Ok(());
    };
    surface
        .resize(width, height)
        .map_err(|error| error.to_string())?;
    let mut buffer = surface.buffer_mut().map_err(|error| error.to_string())?;
    buffer.fill(0x0018_1c_24);
    for (index, button) in buttons.iter().enumerate() {
        let (x, y, w, h) = button_rect(index, size.width, size.height);
        let hover = cursor.is_some_and(|(cx, cy)| {
            cx >= x as f64 && cx < (x + w) as f64 && cy >= y as f64 && cy < (y + h) as f64
        });
        fill_rect(
            &mut buffer,
            size.width as usize,
            size.height as usize,
            x,
            y,
            w,
            h,
            if hover { 0x004c_83c3 } else { 0x0030_5d95 },
        );
        draw_text(
            &mut buffer,
            size.width as usize,
            size.height as usize,
            x + 12,
            y + 14,
            button.label(),
        );
    }
    buffer.present().map_err(|error| error.to_string())
}

fn fill_rect(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    color: u32,
) {
    for py in y..y.saturating_add(h).min(height) {
        for px in x..x.saturating_add(w).min(width) {
            buffer[py * width + px] = color;
        }
    }
}

fn draw_text(buffer: &mut [u32], width: usize, height: usize, x: usize, y: usize, text: &str) {
    for (char_index, character) in text.chars().enumerate() {
        let Some(glyph) = BASIC_FONTS.get(character) else {
            continue;
        };
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..8 {
                if bits & (1 << col) != 0 {
                    fill_rect(
                        buffer,
                        width,
                        height,
                        x + char_index * 16 + col * 2,
                        y + row * 2,
                        2,
                        2,
                        0x00ff_ffff,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Application, hit_button};
    use rustywin_ui::Ui;
    use rustywin_window::Window;

    #[test]
    fn added_windows_receive_distinct_ids() {
        let mut app = Application::new();
        let first = app.add_window(Window::new("First"));
        let second = app.add_window(Window::new("Second"));

        assert_eq!(first.value(), 0);
        assert_eq!(second.value(), 1);
        assert_ne!(first, second);
    }

    #[test]
    fn button_hit_testing_matches_the_drawn_button_area() {
        let mut buttons = Vec::new();
        Ui::new(&mut buttons).button("Click me", || {});

        assert_eq!(hit_button(&buttons, 800, 500, 30.0, 30.0), Some(0));
        assert_eq!(hit_button(&buttons, 800, 500, 10.0, 10.0), None);
    }
}

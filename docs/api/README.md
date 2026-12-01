# Public API

Import the stable entry point with `use rustywin::*;` or
`rustywin::prelude::*`.

- `RustyWin::init()` and `RustyWin::new()` provide the short facade.
- `RustyWin::icon(path)` loads a validated PNG into a native window icon.
- `Application::new_window(title, width, height)` configures a simple window;
  `new_window_with_icon` also applies a loaded icon.
- `Application::add_window`, `on_event`, and `run` manage the native event loop.
- PascalCase compatibility methods are available as `RustyWin::Init()`,
  `RustyWin::Icon(path)`, `Application::NewWindow(title, icon, width, height)`,
  and `Application::Run()`.
- `Window::new` configures title, dimensions, min/max sizes, resizability, and
  initial visibility.
- `ApplicationEvent` reports creation, close request, resize, focus, and redraw
  events.
- `WindowId::value` returns the ID assigned during application setup.
- `RustyWinError` reports event-loop and window-creation failures.

PNG is the currently supported icon file format. The window client area still
has no RustyWin renderer, so text, buttons, and `app.ui(...)` are not available
yet. Rust syntax does not allow `app.Ui { ... }`; closures are the natural API
shape once UI construction is backed by an implementation.

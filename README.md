
![Uploading ChatGPT Image Dec 1, 2026, 12_07_04 PM.png…]()

# RustyWin

RustyWin is a Rust library for building native desktop application windows. It
currently provides native window management, basic window events, and a small
software-rendered button API.

**Vision:** Simple to start. Powerful to build. Rust everywhere.

## Requirements

- Rust 1.85 or newer
- A supported desktop environment for opening native windows

RustyWin is not published on crates.io yet. To try it from this workspace, use
the examples and test app below. For another local project, add a path
dependency:

```toml
[dependencies]
rustywin = { path = "../RustyWin/crates/rustywin" }
```

## Quick start

```rust
use rustywin::prelude::*;

fn main() -> Result<(), RustyWinError> {
    let mut app = Application::new();
    app.new_window("Hello RustyWin", 900, 600);
    app.ui(|ui| {
        ui.button("Click me", || println!("Button clicked!"));
    });
    app.on_event(|window, event| println!("window {}: {event:?}", window.value()));
    app.run()
}
```

The button is drawn in each application window. Move the pointer over it to see
its hover color; left-click it to run the callback. `on_event` also receives a
`ButtonClicked { index }` event. The current UI supports basic buttons only;
layout, richer styling, text controls, and other widgets are not implemented.

## Try it in this workspace

Run the basic native window example:

```powershell
cargo run -p rustywin-example-hello_world
```

Run the button test app:

```powershell
cargo run -p rustywin-mytest
```

Close the app window to stop the event loop. The test app prints a message in
the terminal when its button is clicked.

## RustyWin CLI

Run the CLI directly through Cargo from the workspace:

```powershell
cargo run -p rustywin-cli -- --help
cargo run -p rustywin-cli -- --version
```

To install the `rustywin` command into Cargo's bin directory:

```powershell
cargo install --path tools/rustywin-cli
rustywin --version
```

Make sure `%USERPROFILE%\\.cargo\\bin` is on your `PATH`. The CLI has working
project, Cargo, target, diagnostics, and other utility commands. Commands that
depend on unfinished RustyWin subsystems report that they are unavailable; see
[`docs/cli/`](docs/cli/README.md) for the command list and current limits.

## Current scope

- Native windows with title, dimensions, size constraints, visibility,
  resizability, and optional PNG icons.
- Multiple windows and lifecycle, resize, focus, redraw, and button click
  events.
- Basic button drawing, labels, hover feedback, and left-click callbacks.
- A workspace CLI and nine API example packages.

The button renderer uses software rendering. Windows has been exercised;
support on other platforms has not been verified. Most subsystem crates remain
scaffolds. See [`agent.md`](agent.md) for architecture and implementation
status.

## Development

From the workspace root:

```powershell
cargo fmt --all
cargo check --workspace
cargo test --workspace
cargo run -p rustywin-cli -- --help
```

The workspace contains the public library in `crates/rustywin`, subsystem
crates in `crates/`, the CLI in `tools/rustywin-cli`, examples in `examples/`,
and guides in `docs/`.

## Roadmap

1. Add basic layout and richer widget behavior.
2. Add state and input support for real applications.
3. Implement remaining subsystems and verify platform support individually.

# RustyWin Agent Guide

## Identity and goals
RustyWin is a Rust-first application library/framework by YGstudio97. Its vision is **Simple to start. Powerful to build. Rust everywhere.** UI must remain native Rust; browser-based UI is out of scope. Native OS and GPU APIs may be used through Rust crates.

## Current state
The workspace contains 23 library crates (the public crate plus 22 subsystem crates), one CLI package, nine example packages, a `mytest` API sample, and seven documentation guides. The native window foundation is implemented and was exercised on Windows. The public facade now offers `RustyWin::init/new/icon`, simple window creation, PascalCase compatibility aliases, and validated PNG window icons. Most subsystem crates and eight examples remain scaffolds. No rendering or widgets exist yet.

## Workspace architecture

| Package | Responsibility / current status |
|---|---|
| `rustywin` | Public entry point, `RustyWin` facade, `api` re-exports, and prelude. |
| `rustywin-core` | Shared `WindowId` and `RustyWinError`. |
| `rustywin-runtime` | `Application`, native event loop, multiple windows, and lifecycle dispatch. |
| `rustywin-window` | Native window configuration, `winit` attributes, and validated PNG icon loading. |
| `rustywin-events` | Window lifecycle event enum and `WindowId` re-export. |
| `rustywin-ui` | Scaffold for widgets; no widget implementation. |
| `rustywin-layout` | Scaffold for layout; no layout implementation. |
| `rustywin-style` | Scaffold for style and themes. |
| `rustywin-state` | Scaffold for state management. |
| `rustywin-render` | Scaffold for rendering; no renderer. |
| `rustywin-animation` | Scaffold for animation. |
| `rustywin-input` | Scaffold for input routing. |
| `rustywin-assets` | Scaffold for asset management. |
| `rustywin-platform` | Scaffold for OS integrations. |
| `rustywin-storage` | Scaffold for persistence. |
| `rustywin-network` | Scaffold for network integrations. |
| `rustywin-media` | Scaffold for audio/video integrations. |
| `rustywin-security` | Scaffold for security utilities. |
| `rustywin-accessibility` | Scaffold for accessibility support. |
| `rustywin-i18n` | Scaffold for localization. |
| `rustywin-plugins` | Scaffold for extensions. |
| `rustywin-devtools` | Scaffold for diagnostics. |
| `rustywin-test` | Scaffold for shared test support. |
| `rustywin-cli` | Cargo workflow, project create/init, target/toolchain, resource, configuration, CI, task, and diagnostic commands; subsystem-dependent commands report unavailable. See `docs/cli/README.md`. |

The active dependency direction is `rustywin -> rustywin-runtime -> rustywin-window/rustywin-events/rustywin-core`, with `rustywin-events -> rustywin-core`. Keep dependencies acyclic. Scaffolds have only crate docs until they gain real behavior.

## Public API

```rust
use rustywin::*;

fn main() -> Result<(), RustyWinError> {
    RustyWin::Init();
    let mut app = RustyWin::new();
    app.new_window("Hello", 900, 600);
    app.on_event(|window, event| println!("{}: {event:?}", window.value()));
    app.Run()
}
```

Also available: `RustyWin::icon(path)` and `RustyWin::Icon(path)` load PNG files into native icons; `new_window_with_icon` and PascalCase `NewWindow(title, icon, width, height)` apply one. Window PNG decoding is limited to 1024x1024 and 4 MiB decoded pixels. `RustyWin::init/Init` does not eagerly initialize global state because the native event loop initializes on the thread that calls `run`. Implemented window configuration: title, size, min/max size, resizable, initial visibility, icon. Implemented events: created, close requested, resized, focused, redraw requested. Closing the last window ends `run`. There is no `ui` API or drawing implementation yet.

## CLI and examples
Implemented CLI commands are documented in `docs/cli/README.md`. The following is the requested target catalog; some entries remain unavailable because their subsystem is not implemented:

```text
Project: new, init, generate, create
Development: dev, run, start, watch, preview
Build: build, compile, check, clean, optimize
Test: unit, integration, ui, visual, performance, accessibility, coverage
Target: list, add, remove, check
UI and graphics: component, ui, layout, theme, style, animation, shader, graphics
Assets: assets, fonts, images, resources
Release: package, bundle, installer, export, deploy, release, publish
Extensions: plugin, extension, marketplace
Configuration: config, settings, env, secrets
Data and services: storage, database, network, server, api
Security: security, permission, certificate
Diagnostics: debug, devtools, inspector, profiler, benchmark, memory, gpu
Code and docs: docs, format, lint, analyze, fix, migrate
Automation: git, task, script, workflow, ci, pipeline
System: system, platform, toolchain, project, cache, disk
Other systems: ai, media, audio, video, locale, accessibility
Information: info, doctor, diagnose, report, update, uninstall
Advanced: experimental, feature, advanced
General: help, version
```

Implement command families against real RustyWin capabilities, and move each
command to the available list only after it performs its documented action and
has appropriate checks. Avoid no-op commands presented as functionality.

All nine examples use the public RustyWin API to configure a native window and receive window events. `hello_world` is the basic example. The other eight print which UI capability is missing and open a blank native window; they do not pretend to implement widgets, state, or rendering.

## Dependencies and license
- `winit 0.30.13` for native windows and event dispatch; `png 0.18.1` for window icon decoding.
- Workspace package version `0.1.0`, Rust edition 2024, minimum Rust 1.85.
- MIT license.

## Platform status
Windows: hello-world runtime was launched; window create, resize, redraw, focus, and close were observed. Linux, macOS, Android, iOS, and WebAssembly are unverified. Do not claim support based only on `winit` target availability.

## Build and development
From the repository root:

```sh
cargo metadata --format-version 1 --no-deps
cargo fmt --all
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
cargo run -p rustywin-cli -- --help
cargo run -p rustywin-example-hello_world
```

After meaningful changes, run applicable validation, keep examples aligned with real APIs, and update this guide. Do not add dependencies or subsystem APIs without a concrete use.

## Known limitations
The window client area is not rendered by RustyWin. No widgets, layout, reactive state, input abstraction, or logging setup exists. Eight examples use the window API but do not implement their named UI features. Some CLI commands remain unavailable until the corresponding subsystem is implemented. Other platform behavior is unverified.

## Roadmap
1. Add a minimal renderer and visibly draw content in the native window.
2. Build text/button widgets and basic layout on that renderer.
3. Implement state and input based on real widget needs.
4. Grow platform support, accessibility, storage, networking, tooling, and advanced crates with tests and platform evidence.

## NEXT DEVELOPMENT TASK

### Task
Implement the smallest renderer that draws a deterministic background or primitive into a RustyWin window.

### Why
The native application lifecycle is usable, but the window has no displayed RustyWin content. A renderer is needed before honest widget examples can exist.

### Affected packages
`rustywin-render`, `rustywin-runtime`, `rustywin-window`, public `rustywin`, and `examples/hello_world`.

### Completion criteria
The example visibly renders and responds to redraw/resize; errors are surfaced; checks pass; renderer platform constraints are documented. Do not add fake widget APIs.

## Progress snapshot
- Version: `0.1.0`
- Phase: complete workspace scaffold and initial native window foundation
- Implemented: full workspace membership and package files; native window lifecycle; event forwarding; CLI basics; nine examples using the public API; docs structure.
- Validation: `cargo fmt --all -- --check`, `cargo check --workspace --offline`, `cargo test --workspace --offline` (17 passed), `cargo clippy --workspace --all-targets --offline -- -D warnings`, and `cargo build --workspace --offline` passed. The window-icon test writes and decodes a real temporary PNG and verifies a missing icon path returns an error.
- Example verification: all nine example packages use `rustywin::prelude::*`, configure a window, register an event handler, and have a setup test. `cargo test --workspace` passed with 11 unit tests total; it does not launch the GUI binaries.

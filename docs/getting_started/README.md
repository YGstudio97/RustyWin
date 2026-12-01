# Getting started

RustyWin requires Rust and Cargo. This workspace currently creates native
windows and dispatches basic lifecycle events; it does not render UI content.

From the repository root, run the working example:

```sh
cargo run -p rustywin-example-hello_world
```

In another project, add the `rustywin` crate as a dependency. The current API
is:

```rust
use rustywin::prelude::*;

fn main() -> Result<(), RustyWinError> {
    let mut app = Application::new();
    app.add_window(Window::new("My app").size(900, 600));
    app.run()
}
```

The other sample packages use the same RustyWin window and event API. Each
prints which feature is still missing, then opens a blank native window; they
do not claim to demonstrate widgets or rendering that do not exist yet.

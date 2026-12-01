use rustywin::prelude::*;

const LIMITATION: &str = "Animation and transition APIs are not implemented yet.";

fn build_app() -> Application {
    let mut app = Application::new();
    app.add_window(Window::new("RustyWin Animations (UI pending)").size(900, 600));
    app.on_event(|window, event| println!("window {}: {event:?}", window.value()));
    app
}

fn main() {
    println!("{LIMITATION} Opening a native window to demonstrate the available API.");
    if let Err(error) = build_app().run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::build_app;
    use rustywin::Window;

    #[test]
    fn example_configures_a_rustywin_window() {
        let mut app = build_app();
        assert_eq!(app.add_window(Window::new("Second")).value(), 1);
    }
}

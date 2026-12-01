use rustywin::prelude::*;

fn build_app() -> Application {
    let mut app = Application::new();
    app.add_window(Window::new("Hello RustyWin").size(900, 600));
    app.on_event(|window, event| println!("window {}: {event:?}", window.value()));
    app
}

fn main() -> Result<(), RustyWinError> {
    build_app().run()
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

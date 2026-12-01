use rustywin::*;

fn main() -> Result<(), RustyWinError> {
    RustyWin::Init();

    let mut app = RustyWin::new();
    app.new_window("My RustyWin Test", 800, 500);
    app.ui(|ui| {
        ui.button("Click Me", || println!("RustyWin button clicked!"));
    });
    app.on_event(|window, event| println!("window {}: {event:?}", window.value()));
    app.Run()
}

#[cfg(test)]
mod tests {
    use rustywin::{Application, Window};

    #[test]
    fn api_can_create_an_application_and_window() {
        let mut app = Application::new();
        let id = app.new_window("Test", 640, 480);
        assert_eq!(id.value(), 0);

        let second = app.add_window(Window::new("Second"));
        assert_eq!(second.value(), 1);
    }
}

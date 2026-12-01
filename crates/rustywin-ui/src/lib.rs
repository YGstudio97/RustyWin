//! Small native UI description types used by the RustyWin runtime.

/// A clickable button and its action.
pub struct Button {
    label: String,
    on_click: Box<dyn FnMut()>,
}

impl Button {
    /// Returns the button label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Runs the button callback.
    pub fn activate(&mut self) {
        (self.on_click)();
    }
}

/// Context used by an application to declare its initial UI.
pub struct Ui<'a> {
    buttons: &'a mut Vec<Button>,
}

impl<'a> Ui<'a> {
    /// Creates a UI builder that adds buttons to the supplied collection.
    pub fn new(buttons: &'a mut Vec<Button>) -> Self {
        Self { buttons }
    }

    /// Adds a clickable button with a callback.
    pub fn button(&mut self, label: impl Into<String>, on_click: impl FnMut() + 'static) {
        self.buttons.push(Button {
            label: label.into(),
            on_click: Box::new(on_click),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::Ui;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn button_callback_runs_when_activated() {
        let clicks = Rc::new(Cell::new(0));
        let mut buttons = Vec::new();
        let mut ui = Ui {
            buttons: &mut buttons,
        };
        let callback_clicks = Rc::clone(&clicks);
        ui.button("Click me", move || {
            callback_clicks.set(callback_clicks.get() + 1)
        });

        assert_eq!(buttons[0].label(), "Click me");
        buttons[0].activate();
        assert_eq!(clicks.get(), 1);
    }
}

//! Stable developer-facing facade and convenient application constructor.

pub use rustywin_core::{RustyWinError, WindowId};
pub use rustywin_events::ApplicationEvent;
pub use rustywin_runtime::Application;
pub use rustywin_ui::{Button, Ui};
pub use rustywin_window::{Window, WindowIcon};

/// Short name for a loaded native window icon.
pub type Icon = WindowIcon;

/// Short, beginner-friendly entry point for RustyWin applications.
pub struct RustyWin;

impl RustyWin {
    /// Performs any process-wide initialization required by RustyWin.
    ///
    /// The current window backend requires its event loop to be initialized
    /// on the thread that calls [`Application::run`], so no eager global setup
    /// is needed yet.
    pub fn init() {}

    /// PascalCase compatibility alias for [`RustyWin::init`].
    #[allow(non_snake_case)]
    pub fn Init() {
        Self::init();
    }

    /// Creates a fresh application.
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Application {
        Application::new()
    }

    /// Loads a PNG file as a native window icon.
    pub fn icon(path: impl AsRef<std::path::Path>) -> Result<WindowIcon, RustyWinError> {
        WindowIcon::from_png(path).map_err(RustyWinError::new)
    }

    /// PascalCase compatibility alias for [`RustyWin::icon`].
    #[allow(non_snake_case)]
    pub fn Icon(path: impl AsRef<std::path::Path>) -> Result<WindowIcon, RustyWinError> {
        Self::icon(path)
    }
}

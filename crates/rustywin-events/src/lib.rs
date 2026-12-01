//! Application events forwarded from RustyWin's native window runtime.

pub use rustywin_core::WindowId;

/// Window lifecycle and basic interaction events.
#[derive(Clone, Debug, PartialEq)]
pub enum ApplicationEvent {
    /// A native window was created.
    WindowCreated,
    /// The user or operating system requested that the window close.
    CloseRequested,
    /// The native client area changed size, in physical pixels.
    Resized { width: u32, height: u32 },
    /// The window gained or lost keyboard focus.
    Focused(bool),
    /// The operating system requested a redraw.
    RedrawRequested,
    /// A button in the window was clicked.
    ButtonClicked { index: usize },
}

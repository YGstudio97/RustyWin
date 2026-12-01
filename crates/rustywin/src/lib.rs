//! RustyWin's public entry point for Rust-native application development.
pub mod api;
pub mod prelude;

pub use api::{
    Application, ApplicationEvent, Icon, RustyWin, RustyWinError, Window, WindowIcon, WindowId,
};

//! Core identifiers and error types shared across RustyWin crates.

use std::{error::Error, fmt};

/// Stable RustyWin identifier for a window during one application run.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WindowId(pub(crate) u64);

impl WindowId {
    /// Creates an ID from its numeric value.
    #[doc(hidden)]
    pub const fn from_raw(value: u64) -> Self {
        Self(value)
    }

    /// Returns the numeric identifier assigned by RustyWin.
    pub fn value(self) -> u64 {
        self.0
    }
}

/// Error returned while initializing or running a RustyWin application.
#[derive(Debug)]
pub struct RustyWinError(String);

impl RustyWinError {
    /// Creates an error with a contextual message.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for RustyWinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for RustyWinError {}

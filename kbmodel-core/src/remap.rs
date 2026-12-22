//! The seam an OS remap adapter sits behind.
//!
//! Remapping means: while the app is open, the key at each grid
//! position produces the character the active layout puts there. The
//! analysis side is already deep enough — [`Layout`] answers "which
//! character at this position" ([`Layout::char_at`]) and "which
//! position for this character" ([`Layout::position_of`]) — what is
//! missing is the machine side, and that backend is still undecided
//! (X11, Wayland, uinput/HID, or none at all).
//!
//! So this module is the interface only: a front-end holds a
//! `Box<dyn RemapBackend>`, applies the layout the user picks, and
//! restores when they stop. Whichever backend lands implements
//! [`RemapBackend`]; nothing above it changes.

use crate::layout::layout::Layout;
use core::fmt::{
    Display,
    Formatter,
};

/// A remap backend's report of failure: the backend folds its own
/// errors — device open, ioctl, permissions — into a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemapError(pub String);

impl Display for RemapError
{
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result
    {
        write!(f, "remap failed: {}", self.0)
    }
}

impl std::error::Error for RemapError {}

/// What an OS remap adapter must provide.
pub trait RemapBackend
{
    /// Make typing follow `layout`: from now on, the key at each
    /// position produces that layout's character.
    fn apply(&mut self, layout: &Layout) -> Result<(), RemapError>;

    /// Remove the remap; typing returns to the system default.
    fn restore(&mut self) -> Result<(), RemapError>;
}

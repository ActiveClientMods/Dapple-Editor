//! Reads the hotkeys in an `AutoHotkey` script (version 2) and changes single ones.
//!
//! The new text is always the old one with one place replaced. After each change the script is read again,
//! and the change is refused if any other hotkey would be different. Nothing here runs a script or knows
//! where it is.

mod call;
mod draft;
mod edit;
mod groups;
mod hotkey;
mod key_names;
mod keys;
mod lines;
mod script;

pub use draft::{Draft, Edited};
pub use edit::{Edit, EditError, HotkeyId, NewAction};
pub use groups::Group;
pub use hotkey::{Action, Hotkey};
pub use keys::{Keys, KeysError};
pub use script::{OpenError, Script};

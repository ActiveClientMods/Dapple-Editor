//! Reads the hotkeys in a script of `AutoHotkey` (version 2) or in a file for `whkd`, and changes single ones.
//!
//! The new text is always the old one with one place replaced. After each change the file is read again,
//! and the change is refused if any other hotkey would be different. Nothing here runs a file or knows
//! where it is.

mod autohotkey;
mod draft;
mod edit;
mod groups;
mod hotkey;
mod hotkey_text;
mod key_names;
mod keys;
mod open_error;
mod whkd;

pub use autohotkey::Script;
pub use draft::{Draft, Edited};
pub use edit::{BrokenId, Edit, EditError, HotkeyId, NewAction};
pub use groups::Group;
pub use hotkey::{Action, Hotkey};
pub use hotkey_text::{HotkeyText, Program};
pub use keys::{Keys, KeysError};
pub use open_error::OpenError;
pub use whkd::{BrokenPart, KeyLayout, WhkdMistake, Whkdrc};

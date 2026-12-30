//! Everything that Dapple knows about the programs that run hotkeys: which file runs, whether it has mistakes,
//! and how a running program gets to use a new one.
//!
//! The app only uses [`HotkeyProgram`]. What is written in a file is the job of the crate `hotkeys`.

mod autohotkey;
mod hotkey_program;
mod keyboard;
mod processes;
mod whkd;

pub use autohotkey::{AutoHotkey, Places, RunningScript, RunningScripts, WindowsScripts};
pub use hotkey_program::{Checked, FoundFile, HotkeyProgram, ScriptError, Started};
pub use keyboard::{KeyRecorder, KeyboardHook, RecordError, character_on};
pub use whkd::{RunningWhkd, RunningWhkds, Whkd, WindowsWhkds};

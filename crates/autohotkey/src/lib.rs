//! Everything that Dapple knows about the program `AutoHotkey`: which script runs, whether a script has
//! mistakes, and how a running one is started again.
//!
//! The app only uses [`HotkeyProgram`], so another program for hotkeys could take the place of
//! [`AutoHotkey`]. What is written in a script is the job of the crate `hotkeys`.

mod hotkey_program;
mod key_recorder;
mod keyboard_hook;
mod recording;
mod running_scripts;
mod windows_scripts;

pub use hotkey_program::{AutoHotkey, Checked, HotkeyProgram, Places, ScriptError, Started};
pub use key_recorder::{KeyRecorder, RecordError};
pub use keyboard_hook::KeyboardHook;
pub use running_scripts::{RunningScript, RunningScripts};
pub use windows_scripts::WindowsScripts;

//! The program `AutoHotkey`, version 2.

#[allow(
    clippy::module_inception,
    reason = "the folder and its main type are about the same program"
)]
mod autohotkey;
mod running_scripts;
mod windows_scripts;

pub use autohotkey::{AutoHotkey, Places};
pub use running_scripts::{RunningScript, RunningScripts};
pub use windows_scripts::WindowsScripts;

//! Everything that Dapple knows about komorebi.
//!
//! The app only uses [`SettingsProgram`], so another program could take the place of
//! [`Komorebi`]. This crate talks to komorebi only through its command line, see
//! `docs/development.md`.

mod command_runner;
mod corrections;
mod komorebic;
mod settings_program;
mod system_commands;

pub use command_runner::{CommandRunner, Finished, RunError};
pub use komorebic::{Komorebic, KomorebicError};
pub use settings_program::{DescribeError, FindError, Komorebi, SettingsProgram};
pub use system_commands::SystemCommands;

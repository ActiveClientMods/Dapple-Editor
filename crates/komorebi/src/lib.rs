//! Everything that Dapple knows about komorebi.
//!
//! The app only uses [`SettingsProgram`], so another program could take the place of
//! [`Komorebi`]. This crate talks to komorebi only through its command line, see
//! `docs/development.md`.

mod command_runner;
mod corrections;
mod direct;
mod in_use;
mod komorebic;
mod live;
mod monitor;
mod open_window;
mod restart;
mod rules;
mod schema_address;
mod settings_program;
mod shown;
mod system_commands;

pub use command_runner::{CommandRunner, Finished, RunError};
pub use komorebic::{Komorebic, KomorebicError};
pub use live::Live;
pub use monitor::{Area, Monitor};
pub use open_window::OpenWindow;
pub use settings_program::{CheckError, DescribeError, FindError, Komorebi, SettingsProgram};
pub use system_commands::SystemCommands;

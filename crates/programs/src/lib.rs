//! Runs other programs without a shell or a window, and waits for their answers.

mod command_runner;
mod system_commands;

pub use command_runner::{CommandRunner, Finished, RunError};
pub use system_commands::SystemCommands;

//! The command line of komorebi.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use crate::command_runner::{CommandRunner, RunError};

/// How long a command may take. The slowest ones usually need less than a second.
const LIMIT: Duration = Duration::from_secs(5);

/// Asks `komorebic`, and reads its answers. It only has commands that change nothing.
#[derive(Clone)]
pub struct Komorebic {
    /// The program. Without a folder, Windows looks for it in those of `PATH`.
    program: OsString,
    /// Runs the program.
    runner: Arc<dyn CommandRunner>,
}

impl Komorebic {
    /// Uses this program, and runs it with `runner`.
    #[must_use]
    pub fn new(program: impl Into<OsString>, runner: Arc<dyn CommandRunner>) -> Self {
        Self {
            program: program.into(),
            runner,
        }
    }

    /// The settings file that komorebi reads when it starts, or nothing if it doesn't exist.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` doesn't answer, for example as `KOMOREBI_CONFIG_HOME` is wrong.
    pub fn configuration(&self) -> Result<Option<PathBuf>, KomorebicError> {
        let answer = self.ask("configuration", &["configuration"])?;
        let path = answer.trim();
        Ok((!path.is_empty()).then(|| path.into()))
    }

    /// The JSON schema of the settings file, as the installed version of komorebi reads it.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` doesn't answer, or when its answer isn't JSON.
    pub fn static_config_schema(&self) -> Result<Value, KomorebicError> {
        let command = "static-config-schema";
        let answer = self.ask(command, &[command])?;
        serde_json::from_str(&answer).map_err(|_| KomorebicError::Unreadable { command })
    }

    /// Runs a command and returns what it prints.
    fn ask(&self, command: &'static str, arguments: &[&str]) -> Result<String, KomorebicError> {
        let finished =
            self.runner
                .run(&self.program, arguments, LIMIT)
                .map_err(|error| match error {
                    RunError::NotFound => KomorebicError::Missing,
                    RunError::TooSlow => KomorebicError::TooSlow { command },
                    RunError::Failed(reason) => KomorebicError::NotRun { command, reason },
                })?;
        if !finished.is_success {
            return Err(KomorebicError::Failed { command });
        }
        String::from_utf8(finished.output).map_err(|_| KomorebicError::Unreadable { command })
    }
}

/// Why `komorebic` gave no useful answer.
///
/// What it printed is not part of the error, as it can hold settings or titles of windows.
#[derive(Debug, thiserror::Error)]
pub enum KomorebicError {
    /// The program isn't there.
    #[error(
        "Dapple can't find komorebic, the command line of komorebi. Install komorebi. If you just did, sign out of Windows and in again."
    )]
    Missing,
    /// It didn't answer in time.
    #[error(
        "komorebi took too long to answer \"komorebic {command}\". Try again, and restart komorebi if it happens once more."
    )]
    TooSlow {
        /// The command.
        command: &'static str,
    },
    /// Windows couldn't run it.
    #[error("Windows can't run \"komorebic {command}\". {reason}")]
    NotRun {
        /// The command.
        command: &'static str,
        /// What Windows reported.
        reason: std::io::Error,
    },
    /// It ended with a failure.
    #[error("\"komorebic {command}\" failed. Run it in a terminal to see why.")]
    Failed {
        /// The command.
        command: &'static str,
    },
    /// Its answer can't be read.
    #[error(
        "Dapple doesn't understand the answer of \"komorebic {command}\". This version of komorebi may be too new for it."
    )]
    Unreadable {
        /// The command.
        command: &'static str,
    },
}

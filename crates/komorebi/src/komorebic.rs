//! The command line of komorebi.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use programs::{CommandRunner, Finished, RunError};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::command_help::{ArgumentInfo, CommandInfo, read_arguments, read_commands};
use crate::direct::DirectCommand;
use crate::in_use::in_form_of_file;
use crate::monitor::{Monitor, State};
use crate::open_window::{OpenWindow, find_windows};
use crate::shown::{Shown, find_shown};

/// How long a command may take. The slowest ones usually need less than a second.
const LIMIT: Duration = Duration::from_secs(5);

/// Asks `komorebic`, and reads its answers. Only [`Komorebic::send`] changes something.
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
        let answer = self.ask("configuration")?;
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
        let answer = self.ask(command)?;
        serde_json::from_str(&answer).map_err(|_| KomorebicError::Unreadable { command })
    }

    /// Lets komorebi read a settings file without using it. The answer is why it refuses the file, or
    /// nothing if it doesn't.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` doesn't answer.
    pub fn check(&self, file: &Path) -> Result<Option<String>, KomorebicError> {
        let option = OsStr::new("--komorebi-config");
        let finished = self.run("check", &[option, file.as_os_str()])?;
        Ok((!finished.is_success).then(|| first_error(&finished.errors)))
    }

    /// Whether komorebi is running. Its answer has the titles of all windows and is thrown away.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` can't be asked.
    pub fn is_running(&self) -> Result<bool, KomorebicError> {
        self.run("state", &[]).map(|finished| finished.is_success)
    }

    /// The connected monitors in the order in which komorebi counts them, or nothing if it isn't running.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` can't be asked, or when its answer has another form.
    pub fn monitors(&self) -> Result<Option<Vec<Monitor>>, KomorebicError> {
        Ok(self.state::<State>()?.map(State::into_monitors))
    }

    /// The windows that komorebi arranges, also those on hidden workspaces, or nothing if it isn't
    /// running.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` can't be asked, or when its answer has another form.
    pub fn windows(&self) -> Result<Option<Vec<OpenWindow>>, KomorebicError> {
        Ok(self.state::<Value>()?.as_ref().map(find_windows))
    }

    /// The workspaces that can be seen, one for each monitor in the order in which komorebi counts them.
    /// There are none if komorebi isn't running.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` can't be asked, or when its answer isn't JSON.
    pub fn shown(&self) -> Result<Vec<Shown>, KomorebicError> {
        let state = self.state::<Value>()?;
        Ok(state.as_ref().map(find_shown).unwrap_or_default())
    }

    /// The settings for all windows that the running komorebi uses now, in the form of the settings file.
    /// Those that it doesn't tell are missing. All are missing if it isn't running.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` can't be asked, or when its answer isn't JSON.
    pub fn settings_in_use(&self) -> Result<Value, KomorebicError> {
        let command = "global-state";
        let finished = self.run(command, &[])?;
        if !finished.is_success {
            return Ok(Value::Null);
        }
        serde_json::from_slice(&finished.output)
            .map(|state| in_form_of_file(&state))
            .map_err(|_| KomorebicError::Unreadable { command })
    }

    /// The installed version, such as `0.1.41`.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` doesn't answer, or when its answer has no version.
    pub fn version(&self) -> Result<String, KomorebicError> {
        let command = "--version";
        let answer = self.ask(command)?;
        let version = answer
            .lines()
            .next()
            .and_then(|line| line.split(' ').nth(1));
        version
            .map(|version| version.trim().to_owned())
            .ok_or(KomorebicError::Unreadable { command })
    }

    /// All commands of the installed version, in its order.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` doesn't answer, or when its answer has no commands.
    pub fn commands(&self) -> Result<Vec<CommandInfo>, KomorebicError> {
        let command = "--help";
        let commands = read_commands(&self.ask(command)?);
        if commands.is_empty() {
            return Err(KomorebicError::Unreadable { command });
        }
        Ok(commands)
    }

    /// What has to follow the name of a command. A command that doesn't exist has nothing.
    ///
    /// # Errors
    ///
    /// Fails when `komorebic` can't be asked.
    pub fn arguments(&self, command: &str) -> Result<Vec<ArgumentInfo>, KomorebicError> {
        // Only a name, so that nothing else can be run by it
        let is_name = command.starts_with(|one: char| one.is_ascii_lowercase())
            && command
                .chars()
                .all(|one| one.is_ascii_alphanumeric() || one == '-');
        if !is_name {
            return Ok(Vec::new());
        }
        let help = "help";
        let finished = self.run(help, &[OsStr::new(command)])?;
        Ok(read_arguments(&String::from_utf8_lossy(&finished.output)))
    }

    /// Lets the running komorebi change something at once. The settings file stays as it is.
    ///
    /// # Errors
    ///
    /// Fails when komorebi doesn't run or refuses the command.
    pub fn send(&self, command: &DirectCommand) -> Result<(), KomorebicError> {
        let arguments = command.arguments();
        let arguments: Vec<&OsStr> = arguments.iter().map(OsStr::new).collect();
        let finished = self.run(command.name, &arguments)?;
        let failed = KomorebicError::Failed {
            command: command.name,
        };
        finished.is_success.then_some(()).ok_or(failed)
    }

    /// What komorebi does at the moment, or nothing if it isn't running.
    fn state<State: DeserializeOwned>(&self) -> Result<Option<State>, KomorebicError> {
        let command = "state";
        let finished = self.run(command, &[])?;
        if !finished.is_success {
            return Ok(None);
        }
        serde_json::from_slice(&finished.output)
            .map(Some)
            .map_err(|_| KomorebicError::Unreadable { command })
    }

    /// Runs a command that has to end well, and returns what it prints.
    fn ask(&self, command: &'static str) -> Result<String, KomorebicError> {
        let finished = self.run(command, &[])?;
        if !finished.is_success {
            return Err(KomorebicError::Failed { command });
        }
        String::from_utf8(finished.output).map_err(|_| KomorebicError::Unreadable { command })
    }

    /// Runs a command and waits until it ends.
    fn run(&self, command: &'static str, options: &[&OsStr]) -> Result<Finished, KomorebicError> {
        let arguments = [&[OsStr::new(command)], options].concat();
        self.runner
            .run(&self.program, &arguments, LIMIT)
            .map_err(|error| match error {
                RunError::NotFound => KomorebicError::Missing,
                RunError::TooSlow => KomorebicError::TooSlow { command },
                RunError::Failed(reason) => KomorebicError::NotRun { command, reason },
            })
    }
}

/// The first line that names an error, without the places in the code of komorebi below it.
fn first_error(errors: &[u8]) -> String {
    let errors = String::from_utf8_lossy(errors);
    let line = errors
        .lines()
        .find_map(|line| line.trim().strip_prefix("Error: "));
    line.unwrap_or("It doesn't say why.").trim().to_owned()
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

//! What Dapple needs from a program whose settings it edits.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use document::{Change, ValuePath};
use schema::{Kind, Problem, Setting};
use serde_json::Value;

use crate::corrections::correct;
use crate::direct::{commands_of, find_commands, needs_workspaces};
use crate::komorebic::{Komorebic, KomorebicError};
use crate::live::Live;
use crate::monitor::Monitor;
use crate::open_window::OpenWindow;
use crate::restart::is_kept;
use crate::rules::find_wrong_patterns;
use crate::schema_address::{self, find_other_version};

/// A program with a settings file. The app knows nothing else about it.
pub trait SettingsProgram: Send + Sync {
    /// Finds the settings file that the program uses, or nothing if there is none yet.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program can't tell.
    fn find(&self) -> Result<Option<PathBuf>, FindError>;

    /// Describes all settings that the installed version of the program knows.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program can't tell.
    fn describe(&self) -> Result<Vec<Setting>, DescribeError>;

    /// Finds everything in the settings that the program would refuse or silently ignore.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program can't tell what it allows.
    fn find_problems(&self, settings: &Value) -> Result<Vec<Problem>, DescribeError>;

    /// Finds everything in the settings that the program accepts, but probably not as it was meant.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program can't tell what it allows.
    fn find_hints(&self, settings: &Value) -> Result<Vec<Problem>, DescribeError>;

    /// The installed version.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when nobody can tell.
    fn version(&self) -> Result<String, KomorebicError>;

    /// Lets the program itself read a file, without using it.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program refuses the file or can't tell.
    fn check_file(&self, file: &Path) -> Result<(), CheckError>;

    /// Whether the program goes on with the old value after this change, until it is restarted.
    fn keeps_until_restart(&self, change: &Change) -> bool;

    /// Lets the running program use the new settings at once, as far as it can. It reads the saved file by
    /// itself later, so whatever is left out here only takes longer.
    ///
    /// # Errors
    ///
    /// Fails at the first step that the program refuses. The rest then waits for the file.
    fn apply_at_once(&self, before: &Value, after: &Value) -> Result<(), KomorebicError>;

    /// Lets the running program show changes that are not saved yet, or lets it go back when `wanted` is the
    /// same as `saved`. What it can't show, or couldn't take back, waits until the changes are saved.
    ///
    /// `live` remembers what the program shows. It has to be the same one for each call.
    ///
    /// # Errors
    ///
    /// Fails at the first step that the program refuses. The next call goes on from there.
    fn show_live(
        &self,
        saved: &Value,
        wanted: &Value,
        live: &mut Live,
    ) -> Result<(), KomorebicError>;

    /// Whether the program is running.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when nobody can tell.
    fn is_running(&self) -> Result<bool, KomorebicError>;

    /// The connected monitors in the order in which the program counts them, or nothing if it isn't
    /// running.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when nobody can tell.
    fn monitors(&self) -> Result<Option<Vec<Monitor>>, KomorebicError>;

    /// The windows that the program arranges, or nothing if it isn't running.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when nobody can tell.
    fn windows(&self) -> Result<Option<Vec<OpenWindow>>, KomorebicError>;

    /// The installed version, if nobody compared the layouts that Dapple draws with it.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when nobody can tell.
    fn unmeasured_version(&self) -> Result<Option<String>, KomorebicError>;
}

/// The version of komorebi that arranged the windows for `docs/layouts.md`.
const MEASURED_VERSION: &str = "0.1.41";

/// Why the settings file can't be found.
#[derive(Debug, thiserror::Error)]
pub enum FindError {
    /// The variable with the folder is set, and komorebi can't use it.
    #[error(
        "KOMOREBI_CONFIG_HOME is set to \"{}\", and komorebi can't use this folder. Correct the variable, or choose the settings file yourself.",
        .0.display()
    )]
    Folder(OsString),
    /// The command line of komorebi gave no answer.
    #[error("{0} You can also choose the settings file yourself.")]
    Komorebic(#[from] KomorebicError),
}

/// Why the settings can't be described.
#[derive(Debug, thiserror::Error)]
#[error("Dapple can't show the settings, as komorebi doesn't say which ones it has. {0}")]
pub struct DescribeError(#[from] KomorebicError);

/// Why a file isn't good for the program.
#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    /// The program can't use it.
    #[error("komorebi refuses the settings. Its reason: {0}")]
    Refused(String),
    /// The program gave no answer.
    #[error("{0}")]
    Komorebic(#[from] KomorebicError),
}

/// The window manager komorebi.
pub struct Komorebi {
    /// Its command line.
    komorebic: Komorebic,
    /// The value of `KOMOREBI_CONFIG_HOME`. It is only used to explain a failure.
    config_home: Option<OsString>,
}

impl Komorebi {
    /// Asks komorebi through `komorebic`, which gets the same `KOMOREBI_CONFIG_HOME` as Dapple.
    #[must_use]
    pub fn new(komorebic: Komorebic, config_home: Option<OsString>) -> Self {
        Self {
            komorebic,
            config_home,
        }
    }

    /// The new settings with the defaults of those that were taken out of the saved ones, as far as komorebi
    /// tells them. Others stay out, as their value in use can be another one.
    fn with_defaults(&self, saved: &Value, wanted: &Value) -> Result<Value, KomorebicError> {
        let mut wanted = wanted.clone();
        let (Some(saved), Some(all)) = (saved.as_object(), wanted.as_object_mut()) else {
            return Ok(wanted);
        };
        let is_set = |value: Option<&Value>| value.is_some_and(|value| !value.is_null());
        let is_taken_out = |name: &str| is_set(saved.get(name)) && !is_set(all.get(name));
        if !saved.keys().any(|name| is_taken_out(name)) {
            return Ok(wanted);
        }
        let mut described = self.describe().map_err(|error| error.0)?;
        described.retain(|setting| is_taken_out(&setting.name));
        let defaults = described
            .into_iter()
            .filter_map(|setting| Some((setting.name, setting.default?)));
        all.extend(defaults);
        Ok(wanted)
    }

    /// Describes the whole file as one group.
    fn whole(&self) -> Result<Kind, DescribeError> {
        Ok(Kind::Group {
            settings: self.describe()?,
            refuses_others: false,
        })
    }
}

impl SettingsProgram for Komorebi {
    fn find(&self) -> Result<Option<PathBuf>, FindError> {
        self.komorebic
            .configuration()
            .map_err(|error| match (&error, &self.config_home) {
                (KomorebicError::Failed { .. }, Some(folder)) => FindError::Folder(folder.clone()),
                _ => error.into(),
            })
    }

    fn describe(&self) -> Result<Vec<Setting>, DescribeError> {
        let mut schema = self.komorebic.static_config_schema()?;
        correct(&mut schema);
        Ok(schema::read(&schema))
    }

    fn find_problems(&self, settings: &Value) -> Result<Vec<Problem>, DescribeError> {
        let mut problems = schema::check(&self.whole()?, settings);
        problems.extend(find_wrong_patterns(settings));
        Ok(problems)
    }

    fn find_hints(&self, settings: &Value) -> Result<Vec<Problem>, DescribeError> {
        let mut hints = schema::find_hints(&self.whole()?, settings);
        let address = ValuePath::new(vec![schema_address::NAME.into()]);
        hints.retain(|hint| hint.path != address);
        hints.extend(find_other_version(settings, &self.version()?));
        Ok(hints)
    }

    fn version(&self) -> Result<String, KomorebicError> {
        self.komorebic.version()
    }

    fn check_file(&self, file: &Path) -> Result<(), CheckError> {
        match self.komorebic.check(file)? {
            Some(reason) => Err(CheckError::Refused(reason)),
            None => Ok(()),
        }
    }

    fn keeps_until_restart(&self, change: &Change) -> bool {
        is_kept(change)
    }

    fn apply_at_once(&self, before: &Value, after: &Value) -> Result<(), KomorebicError> {
        let shown = if needs_workspaces(before, after) {
            self.komorebic.shown()?
        } else {
            Vec::new()
        };
        find_commands(before, after, &shown)
            .iter()
            .try_for_each(|command| self.komorebic.send(command))
    }

    fn show_live(
        &self,
        saved: &Value,
        wanted: &Value,
        live: &mut Live,
    ) -> Result<(), KomorebicError> {
        let mut shown = if live.has_workspaces() || needs_workspaces(saved, wanted) {
            self.komorebic.shown()?
        } else {
            Vec::new()
        };
        live.add_workspaces(&mut shown);
        let before = commands_of(saved, wanted, &shown);
        let after = commands_of(&self.with_defaults(saved, wanted)?, wanted, &shown);
        let in_use = if live.lacks_way_back(&before, &after) {
            commands_of(&self.komorebic.settings_in_use()?, wanted, &[])
        } else {
            Vec::new()
        };
        for step in live.steps(&before, &after, &in_use) {
            self.komorebic.send(step.command())?;
            live.remember(step);
        }
        live.forget_saved(&before);
        Ok(())
    }

    fn is_running(&self) -> Result<bool, KomorebicError> {
        self.komorebic.is_running()
    }

    fn monitors(&self) -> Result<Option<Vec<Monitor>>, KomorebicError> {
        self.komorebic.monitors()
    }

    fn windows(&self) -> Result<Option<Vec<OpenWindow>>, KomorebicError> {
        self.komorebic.windows()
    }

    fn unmeasured_version(&self) -> Result<Option<String>, KomorebicError> {
        let version = self.komorebic.version()?;
        Ok((version != MEASURED_VERSION).then_some(version))
    }
}

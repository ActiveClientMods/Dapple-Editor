//! What Dapple needs from a program whose settings it edits.

use std::ffi::OsString;
use std::path::PathBuf;

use schema::Setting;

use crate::corrections::correct;
use crate::komorebic::{Komorebic, KomorebicError};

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
}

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
}

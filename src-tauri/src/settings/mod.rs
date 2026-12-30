//! The settings file that is open in the window.

mod check;
pub mod commands;
mod live;
mod only_inside;
mod opened_file;
mod profiles;
mod restore;
mod review;
mod save;
mod settings_edit;
mod settings_file;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use document::Draft;
use komorebi::{Live, Monitor, OpenWindow, SettingsProgram};
use saving::{Backups, FileSystem, SafeSave, SaveError};
use schema::Setting;
use tracing::{info, warn};

pub use self::only_inside::OnlyInside;
use self::opened_file::OpenedFile;
pub use self::profiles::ProfileView;
use self::settings_edit::SettingsEdit;
use self::settings_file::Content;
pub use self::settings_file::SettingsFile;
use crate::preferences::PreferenceStore;

/// The sentence for a step that needs an open file.
const NOTHING_OPEN: &str = "No settings file is open. Choose one first.";

/// The sentence for a step that needs a running komorebi.
const NOT_RUNNING: &str =
    "komorebi isn't running, so nobody can tell which windows it arranges. Start it and try again.";

/// The sentence for a file that can't hold settings. Windows would run some of them instead of showing their text.
const NO_SETTINGS_FILE: &str =
    "This is no settings file. Choose one whose name ends with \".json\".";

/// The sentence for a step that needs settings without a mistake.
const HAS_MISTAKE: &str = "The settings file has a mistake. Correct it first.";

/// Finds and reads the settings file, and keeps the one that is open with its changes.
pub struct Settings {
    /// The program that uses the settings.
    program: Box<dyn SettingsProgram>,
    /// Reads and writes the file.
    files: Box<dyn FileSystem>,
    /// Where earlier versions of the file go.
    backup_folder: PathBuf,
    /// What the user chose for Dapple itself.
    preferences: Arc<PreferenceStore>,
    /// The file that is open.
    opened: Mutex<Option<OpenedFile>>,
    /// What the program shows although it isn't saved.
    live: Mutex<Live>,
}

impl Settings {
    /// Starts without an open file. Backups go to `backup_folder`, which doesn't have to exist yet.
    pub fn new(
        program: Box<dyn SettingsProgram>,
        files: Box<dyn FileSystem>,
        backup_folder: PathBuf,
        preferences: Arc<PreferenceStore>,
    ) -> Self {
        Self {
            program,
            files,
            backup_folder,
            preferences,
            opened: Mutex::new(None),
            live: Mutex::default(),
        }
    }

    /// Opens the file that the user wants at the start. Usually that is the one that the program uses.
    /// There is nothing to open if it doesn't exist yet.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be found or read.
    fn find(&self) -> Result<Option<SettingsFile>, String> {
        let last = self.preferences.start_file();
        if let Some(last) = last.filter(|path| path.exists()) {
            return self.open(&last).map(Some);
        }
        let found = self.program.find().map_err(|error| {
            warn!("The settings file was not found");
            error.to_string()
        })?;
        found.map(|path| self.open(&path)).transpose()
    }

    /// Opens a file. If that fails, the one from before stays open.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file is of another kind or can't be read.
    fn open(&self, path: &Path) -> Result<SettingsFile, String> {
        let ending = path.extension().unwrap_or_default();
        if !ending.eq_ignore_ascii_case("json") {
            return Err(NO_SETTINGS_FILE.to_owned());
        }
        let file = self.read(path)?;
        if self.path().is_ok_and(|open| open != path) {
            // Afterwards nobody knows what the old file says
            self.stop_showing_changes();
        }
        let bytes = file.content().len();
        let opened = OpenedFile::new(file);
        let view = opened.view();
        info!(
            bytes,
            is_editable = matches!(view.content, Content::Editable { .. }),
            "Opened the settings file"
        );
        *self.lock() = Some(opened);
        self.preferences.remember_file(path);
        Ok(view)
    }

    /// Reads a file and remembers its content.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be read.
    fn read(&self, path: &Path) -> Result<saving::OpenedFile, String> {
        let backups = self.backup_store();
        let opened = SafeSave::new(&*self.files, &backups).open(path);
        opened.map_err(|error| match error {
            SaveError::Unreadable(reason) => {
                warn!(kind = %reason.error().kind(), "The settings file can't be read");
                format!("\"{}\" can't be read. {reason}", path.display())
            }
            other => other.to_string(),
        })
    }

    /// The path of the open file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open.
    fn path(&self) -> Result<PathBuf, String> {
        let opened = self.lock();
        let opened = opened.as_ref().ok_or(NOTHING_OPEN)?;
        Ok(opened.path().to_owned())
    }

    /// Describes all settings that the program knows.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program can't tell.
    fn describe(&self) -> Result<Vec<Setting>, String> {
        self.program.describe().map_err(|error| {
            warn!("The settings can't be described");
            error.to_string()
        })
    }

    /// The connected monitors as the program counts them, or nothing if it isn't running.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program can't be asked.
    pub fn monitors(&self) -> Result<Option<Vec<Monitor>>, String> {
        self.program.monitors().map_err(|error| {
            warn!("The monitors can't be listed");
            error.to_string()
        })
    }

    /// The windows that the program arranges. Their titles must not get into the log.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program isn't running or can't be asked.
    pub fn windows(&self) -> Result<Vec<OpenWindow>, String> {
        let windows = self.program.windows().map_err(|error| {
            warn!("The windows can't be listed");
            error.to_string()
        })?;
        windows.ok_or_else(|| NOT_RUNNING.to_owned())
    }

    /// The installed version of the program, if nobody compared the layouts that Dapple draws with it.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program can't be asked.
    pub fn unmeasured_version(&self) -> Result<Option<String>, String> {
        self.program.unmeasured_version().map_err(|error| {
            warn!("The version is unknown");
            error.to_string()
        })
    }

    /// Changes one setting. The file on the disk stays as it is.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the change can't be made. Nothing is changed then.
    fn edit(&self, edit: SettingsEdit) -> Result<SettingsFile, String> {
        self.change(|draft| {
            draft.apply(edit.into()).map_err(|error| {
                warn!("A change was not made");
                error.to_string()
            })
        })
    }

    /// Takes the last change back.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file can be edited.
    fn undo(&self) -> Result<SettingsFile, String> {
        self.change(|draft| {
            draft.undo();
            Ok(())
        })
    }

    /// Brings the last undone change back.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file can be edited.
    fn redo(&self) -> Result<SettingsFile, String> {
        self.change(|draft| {
            draft.redo();
            Ok(())
        })
    }

    /// Changes the draft of the open file and shows the result.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when there is nothing to edit, or when `change` fails.
    fn change(
        &self,
        change: impl FnOnce(&mut Draft) -> Result<(), String>,
    ) -> Result<SettingsFile, String> {
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        let draft = opened.draft().ok_or(HAS_MISTAKE)?;
        change(draft)?;
        Ok(opened.view())
    }

    /// The earlier versions of all files.
    fn backup_store(&self) -> Backups<'_> {
        let kept = self.preferences.preferences().kept_backups;
        Backups::new(&*self.files, self.backup_folder.clone()).keeping(kept.into())
    }

    /// The open file. Nobody else can use it until the result is dropped.
    fn lock(&self) -> MutexGuard<'_, Option<OpenedFile>> {
        self.opened.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests;

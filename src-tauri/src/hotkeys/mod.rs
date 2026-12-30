//! The script with the hotkeys that is open in the window.

pub mod commands;
mod hotkey_edit;
mod hotkey_file;
mod opened_script;
mod save;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use autohotkey::{HotkeyProgram, KeyRecorder};
use hotkeys::{Draft, Keys};
use komorebi::Komorebic;
use saving::{Backups, FileSystem, SafeSave, SaveError};
use tracing::{info, warn};

use self::hotkey_edit::HotkeyEdit;
use self::hotkey_file::{HotkeyContent, HotkeyFile};
use self::opened_script::OpenedScript;
use crate::files::Versions;
use crate::preferences::PreferenceStore;

/// The sentence for a step that needs an open script.
const NOTHING_OPEN: &str = "No script with hotkeys is open. Choose one first.";

/// The sentence for a step that needs a script that Dapple can read.
const NOT_EDITABLE: &str =
    "Dapple can't edit this script. Correct it first, or choose another one.";

/// What is needed from outside to work with hotkeys.
pub struct Outside {
    /// The program that runs the script.
    pub program: Box<dyn HotkeyProgram>,
    /// Knows which commands a hotkey can run.
    pub komorebic: Komorebic,
    /// Records keys.
    pub recorder: Box<dyn KeyRecorder>,
    /// Reads and writes the script.
    pub files: Box<dyn FileSystem>,
}

/// Finds and reads the script, and keeps the one that is open with its changes.
pub struct Hotkeys {
    /// Everything outside of Dapple.
    outside: Outside,
    /// Where earlier versions of the script go.
    backup_folder: PathBuf,
    /// What the user chose for Dapple itself.
    preferences: Arc<PreferenceStore>,
    /// The script that is open.
    opened: Mutex<Option<OpenedScript>>,
}

impl Hotkeys {
    /// Starts without an open script. Backups go to `backup_folder`, which doesn't have to exist yet.
    pub fn new(
        outside: Outside,
        backup_folder: PathBuf,
        preferences: Arc<PreferenceStore>,
    ) -> Self {
        Self {
            outside,
            backup_folder,
            preferences,
            opened: Mutex::new(None),
        }
    }

    /// Whether there are changes that would be lost with the script.
    pub fn has_changes(&self) -> bool {
        self.lock()
            .as_mut()
            .and_then(OpenedScript::draft)
            .is_some_and(|draft| draft.is_changed())
    }

    /// Opens the script that the user chose once, or else the one that is used for komorebi. There is nothing
    /// to open if nobody finds one.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the script can't be found or read.
    fn find(&self) -> Result<Option<HotkeyFile>, String> {
        if let Some(chosen) = self.preferences.script().filter(|path| path.exists()) {
            return self.open(&chosen).map(Some);
        }
        let found = self.outside.program.find().map_err(|error| {
            warn!(%error, "The scripts that run are unknown");
            "Windows doesn't tell which scripts run. Choose the one with your hotkeys.".to_owned()
        })?;
        found.map(|path| self.open(&path)).transpose()
    }

    /// Opens a script. If that fails, the one from before stays open.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the script can't be read.
    fn open(&self, path: &Path) -> Result<HotkeyFile, String> {
        let file = self.read(path)?;
        let bytes = file.content().len();
        let opened = OpenedScript::new(file);
        let view = opened.view();
        info!(
            bytes,
            is_editable = matches!(view.content, HotkeyContent::Editable { .. }),
            "Opened a script with hotkeys"
        );
        *self.lock() = Some(opened);
        Ok(view)
    }

    /// Reads a script and remembers its content.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the script can't be read.
    fn read(&self, path: &Path) -> Result<saving::OpenedFile, String> {
        let backups = self.backup_store();
        let opened = SafeSave::new(&*self.outside.files, &backups).open(path);
        opened.map_err(|error| match error {
            SaveError::Unreadable(reason) => {
                warn!(kind = %reason.error().kind(), "The script can't be read");
                format!("\"{}\" can't be read. {reason}", path.display())
            }
            other => other.to_string(),
        })
    }

    /// The path of the open script.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no script is open.
    fn path(&self) -> Result<PathBuf, String> {
        let opened = self.lock();
        Ok(opened.as_ref().ok_or(NOTHING_OPEN)?.path().to_owned())
    }

    /// Changes one hotkey. The script on the disk stays as it is.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the change can't be made. Nothing is changed then.
    fn edit(&self, edit: HotkeyEdit) -> Result<HotkeyFile, String> {
        self.change(|draft| {
            draft.apply(edit.into()).map_err(|error| {
                info!("A hotkey was not changed");
                error.to_string()
            })
        })
    }

    /// Changes the draft of the open script and shows the result.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when there is nothing to edit, or when `change` fails.
    fn change(
        &self,
        change: impl FnOnce(&mut Draft) -> Result<(), String>,
    ) -> Result<HotkeyFile, String> {
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        change(opened.draft().ok_or(NOT_EDITABLE)?)?;
        Ok(opened.view())
    }

    /// Waits until the user presses keys, and returns them as people read them. The answer is nothing when
    /// they press none.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when Windows doesn't allow it.
    fn record_keys(&self) -> Result<Option<String>, String> {
        info!("Waiting for keys");
        let recorded = self.outside.recorder.record().map_err(|error| {
            warn!("Keys can't be recorded");
            error.to_string()
        })?;
        info!(
            is_recorded = recorded.is_some(),
            "No longer waiting for keys"
        );
        Ok(recorded.map(|written| Keys::from_script(&written).map_or(written, |keys| keys.text())))
    }

    /// The earlier versions of the open script.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no script is open.
    fn versions(&self) -> Result<Versions<'_>, String> {
        Ok(Versions::new(self.backup_store(), self.path()?))
    }

    /// The earlier versions of all files.
    fn backup_store(&self) -> Backups<'_> {
        let kept = self.preferences.preferences().kept_backups;
        Backups::new(&*self.outside.files, self.backup_folder.clone()).keeping(kept.into())
    }

    /// The open script. Nobody else can use it until the result is dropped.
    fn lock(&self) -> MutexGuard<'_, Option<OpenedScript>> {
        self.opened.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests;

//! The file with the hotkeys that is open in the window.

pub mod commands;
mod hotkey_edit;
mod hotkey_file;
mod messages;
mod opened_hotkeys;
mod save;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use hotkey_programs::{FoundFile, HotkeyProgram, KeyRecorder};
use hotkeys::{Draft, KeyLayout, Keys, Program};
use komorebi::Komorebic;
use saving::{Backups, FileSystem, SafeSave, SaveError};
use tracing::{info, warn};

use self::hotkey_edit::HotkeyEdit;
use self::hotkey_file::{HotkeyContent, HotkeyFile};
use self::opened_hotkeys::OpenedHotkeys;
use crate::files::Versions;
use crate::preferences::PreferenceStore;

/// The sentence for a step that needs an open file.
const NOTHING_OPEN: &str = "No file with hotkeys is open. Choose one first.";

/// The sentence for a step that needs a file that Dapple can read.
const NOT_EDITABLE: &str = "Dapple can't edit this file. Correct it first, or choose another one.";

/// What is needed from outside to work with hotkeys.
pub struct Outside {
    /// The program that runs scripts.
    pub autohotkey: Box<dyn HotkeyProgram>,
    /// The other program for hotkeys.
    pub whkd: Box<dyn HotkeyProgram>,
    /// Knows which commands a hotkey can run.
    pub komorebic: Komorebic,
    /// Records keys.
    pub recorder: Box<dyn KeyRecorder>,
    /// The character on a key, by the number that Windows has for it.
    pub character_on: fn(u8) -> Option<char>,
    /// Reads and writes the files.
    pub files: Box<dyn FileSystem>,
}

impl Outside {
    /// The program that runs a kind of file.
    fn program(&self, program: Program) -> &dyn HotkeyProgram {
        match program {
            Program::AutoHotkey => &*self.autohotkey,
            Program::Whkd => &*self.whkd,
        }
    }

    /// What is on the keys of the keyboard. The user can switch to another one at any time.
    fn layout(&self) -> KeyLayout {
        KeyLayout::new(self.character_on)
    }
}

/// Finds and reads the file, and keeps the one that is open with its changes.
pub struct Hotkeys {
    /// Everything outside of Dapple.
    outside: Outside,
    /// Where earlier versions of the file go.
    backup_folder: PathBuf,
    /// What the user chose for Dapple itself.
    preferences: Arc<PreferenceStore>,
    /// The file that is open.
    opened: Mutex<Option<OpenedHotkeys>>,
}

impl Hotkeys {
    /// Starts without an open file. Backups go to `backup_folder`, which doesn't have to exist yet.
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

    /// Whether there are changes that would be lost with the file.
    pub fn has_changes(&self) -> bool {
        self.lock()
            .as_mut()
            .and_then(OpenedHotkeys::draft)
            .is_some_and(|draft| draft.is_changed())
    }

    /// Opens the file that the user chose once, or else the one that is used for komorebi. There is nothing
    /// to open if nobody finds one.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be found or read.
    fn find(&self) -> Result<Option<HotkeyFile>, String> {
        if let Some(chosen) = self.preferences.script().filter(|path| path.exists()) {
            return self.open(&chosen).map(Some);
        }
        self.find_used()?.map(|path| self.open(&path)).transpose()
    }

    /// Finds the file that is used for komorebi. One that runs comes before one that is only there.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when nothing is found because Windows doesn't tell what runs.
    fn find_used(&self) -> Result<Option<PathBuf>, String> {
        let mut found: Vec<FoundFile> = Vec::new();
        let mut is_known = true;
        for program in [Program::AutoHotkey, Program::Whkd] {
            match self.outside.program(program).find() {
                Ok(file) => found.extend(file),
                Err(error) => {
                    warn!(%error, program = program.name(), "Nobody knows what runs");
                    is_known = false;
                }
            }
        }
        // The first of two that are equal wins
        let best = found.into_iter().min_by_key(|one| !one.is_running);
        if best.is_none() && !is_known {
            return Err(
                "Windows doesn't tell which hotkeys run. Choose the file with yours.".to_owned(),
            );
        }
        Ok(best.map(|one| one.path))
    }

    /// Opens a file. If that fails, the one from before stays open.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be read.
    fn open(&self, path: &Path) -> Result<HotkeyFile, String> {
        let file = self.read(path)?;
        let bytes = file.content().len();
        let opened = OpenedHotkeys::new(file, &self.outside.layout());
        let view = opened.view();
        info!(
            bytes,
            is_editable = matches!(view.content, HotkeyContent::Editable { .. }),
            program = opened.program().name(),
            "Opened a file with hotkeys"
        );
        *self.lock() = Some(opened);
        Ok(view)
    }

    /// Reads a file and remembers its content.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be read.
    fn read(&self, path: &Path) -> Result<saving::OpenedFile, String> {
        let backups = self.backup_store();
        let opened = SafeSave::new(&*self.outside.files, &backups).open(path);
        opened.map_err(|error| match error {
            SaveError::Unreadable(reason) => {
                warn!(kind = %reason.error().kind(), "The file with hotkeys can't be read");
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
        Ok(opened.as_ref().ok_or(NOTHING_OPEN)?.path().to_owned())
    }

    /// Changes one hotkey. The file on the disk stays as it is.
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

    /// Changes the draft of the open file and shows the result.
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

    /// The earlier versions of the open file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open.
    fn versions(&self) -> Result<Versions<'_>, String> {
        Ok(Versions::new(self.backup_store(), self.path()?))
    }

    /// The earlier versions of all files.
    fn backup_store(&self) -> Backups<'_> {
        let kept = self.preferences.preferences().kept_backups;
        Backups::new(&*self.outside.files, self.backup_folder.clone()).keeping(kept.into())
    }

    /// The open file. Nobody else can use it until the result is dropped.
    fn lock(&self) -> MutexGuard<'_, Option<OpenedHotkeys>> {
        self.opened.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests;

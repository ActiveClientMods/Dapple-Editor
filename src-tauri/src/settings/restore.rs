//! Earlier versions of the settings file.

use tracing::info;

use super::settings_file::SettingsFile;
use super::{NOTHING_OPEN, Settings};
use crate::files::comparison::{ComparedLine, compare};
use crate::files::{SaveOutcome, Versions};

impl Settings {
    /// The earlier versions of the open file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open.
    pub(super) fn versions(&self) -> Result<Versions<'_>, String> {
        Ok(Versions::new(self.backup_store(), self.path()?))
    }

    /// Shows which lines of the file on the disk change when an earlier version is restored.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when one of the two can't be read.
    pub(super) fn compare_with_backup(&self, id: u64) -> Result<Vec<Vec<ComparedLine>>, String> {
        self.compare_with(&self.versions()?.read(id)?)
    }

    /// Shows which lines of the file on the disk change when it gets this content.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open.
    pub(super) fn compare_with(&self, content: &[u8]) -> Result<Vec<Vec<ComparedLine>>, String> {
        let opened = self.lock();
        let opened = opened.as_ref().ok_or(NOTHING_OPEN)?;
        Ok(compare(
            &String::from_utf8_lossy(opened.file().content()),
            &String::from_utf8_lossy(content),
        ))
    }

    /// Replaces the file by an earlier version. The version from now is kept too, so this can be undone.
    /// Changes that are not saved are gone.
    ///
    /// komorebi isn't asked whether it accepts the old version. The user must always get it back.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user that says what happened to the file.
    pub(super) fn restore(&self, id: u64) -> Result<SaveOutcome<SettingsFile>, String> {
        let content = self.versions()?.read(id)?;
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        info!("Restores an earlier version");
        let outcome = self.replace(opened, &content, &|_| Ok(()), "Restored.")?;
        if matches!(outcome, SaveOutcome::Saved { .. }) {
            // Nobody knows which profile it was then
            self.preferences.remember_profile(opened.path(), None);
        }
        Ok(outcome)
    }
}

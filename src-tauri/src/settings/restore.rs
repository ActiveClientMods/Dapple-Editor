//! Earlier versions of the settings file.

use saving::{Backup, BackupError};
use serde::Serialize;
use tracing::{info, warn};
use ts_rs::TS;

use super::comparison::{ComparedLine, compare};
use super::save::SaveOutcome;
use super::{NOTHING_OPEN, Settings};

/// An earlier version of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EarlierVersion {
    /// Tells it apart from the others. It is also the time when it was replaced, in milliseconds since
    /// 1970.
    #[ts(type = "number")]
    pub id: u64,
    /// Whether it is the first one. It stays until the user deletes it.
    pub is_first: bool,
}

impl From<&Backup> for EarlierVersion {
    fn from(backup: &Backup) -> Self {
        Self {
            id: backup.milliseconds(),
            is_first: backup.is_first(),
        }
    }
}

impl Settings {
    /// Lists the earlier versions of the open file, the newest one first.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open or the list can't be read.
    pub(super) fn backups(&self) -> Result<Vec<EarlierVersion>, String> {
        let backups = self.backup_store().list(&self.path()?);
        let backups = backups.map_err(to_sentence)?;
        Ok(backups.iter().map(EarlierVersion::from).collect())
    }

    /// Shows which lines of the file on the disk change when an earlier version is restored.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when one of the two can't be read.
    pub(super) fn compare_with_backup(&self, id: u64) -> Result<Vec<Vec<ComparedLine>>, String> {
        let earlier = self.read_backup(id)?;
        let opened = self.lock();
        let opened = opened.as_ref().ok_or(NOTHING_OPEN)?;
        Ok(compare(
            &String::from_utf8_lossy(opened.file().content()),
            &String::from_utf8_lossy(&earlier),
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
    pub(super) fn restore(&self, id: u64) -> Result<SaveOutcome, String> {
        let content = self.read_backup(id)?;
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        info!("Restores an earlier version");
        self.replace(opened, &content, &|_| Ok(()), "Restored.")
    }

    /// Deletes one earlier version for good. Without an `id`, it deletes all versions of the open file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open or a version can't be deleted. Others can
    /// be gone then.
    pub(super) fn delete_backups(&self, id: Option<u64>) -> Result<(), String> {
        let store = self.backup_store();
        let deleted = match id {
            Some(id) => vec![self.find_backup(id)?],
            None => store.list(&self.path()?).map_err(to_sentence)?,
        };
        info!(count = deleted.len(), "Deletes earlier versions");
        let mut deleted = deleted.iter();
        deleted
            .try_for_each(|backup| store.remove(backup))
            .map_err(to_sentence)
    }

    /// Reads an earlier version of the open file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open or the version can't be read.
    fn read_backup(&self, id: u64) -> Result<Vec<u8>, String> {
        let backup = self.find_backup(id)?;
        self.backup_store().read(&backup).map_err(to_sentence)
    }

    /// Finds an earlier version of the open file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open or the version is gone.
    fn find_backup(&self, id: u64) -> Result<Backup, String> {
        let backups = self.backup_store().list(&self.path()?);
        let mut backups = backups.map_err(to_sentence)?.into_iter();
        backups
            .find(|one| one.milliseconds() == id)
            .ok_or_else(|| "This version isn't there any more. Choose another one.".to_owned())
    }
}

/// What the user reads about a problem with backups.
fn to_sentence(error: BackupError) -> String {
    warn!("Something is wrong with the backups");
    error.to_string()
}

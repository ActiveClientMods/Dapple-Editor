//! Earlier versions of the settings file.

use saving::Backup;
use serde::Serialize;
use tracing::info;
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
    /// Whether it is the version from before the first change that Dapple saved.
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
        let path = self.path()?;
        let backups = self.backup_store().list(&path);
        let backups = backups.map_err(|error| error.to_string())?;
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

    /// Reads an earlier version of the open file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open or the version can't be read.
    fn read_backup(&self, id: u64) -> Result<Vec<u8>, String> {
        let path = self.path()?;
        let store = self.backup_store();
        let backups = store.list(&path).map_err(|error| error.to_string())?;
        let backup = backups.iter().find(|one| one.milliseconds() == id);
        let backup = backup.ok_or("This version isn't there any more. Choose another one.")?;
        store.read(backup).map_err(|error| error.to_string())
    }
}

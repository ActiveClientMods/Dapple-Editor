//! Earlier versions of a file.

use std::path::PathBuf;

use saving::{Backup, BackupError, Backups};
use serde::Serialize;
use tracing::{info, warn};
use ts_rs::TS;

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

/// The earlier versions of one file.
pub struct Versions<'files> {
    /// The earlier versions of all files.
    store: Backups<'files>,
    /// The file.
    path: PathBuf,
}

impl<'files> Versions<'files> {
    /// Looks for versions of the file at `path`.
    pub fn new(store: Backups<'files>, path: PathBuf) -> Self {
        Self { store, path }
    }

    /// Lists them, the newest one first.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the list can't be read.
    pub fn list(&self) -> Result<Vec<EarlierVersion>, String> {
        let backups = self.store.list(&self.path).map_err(to_sentence)?;
        Ok(backups.iter().map(EarlierVersion::from).collect())
    }

    /// Reads one of them.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when it can't be read.
    pub fn read(&self, id: u64) -> Result<Vec<u8>, String> {
        self.store.read(&self.find(id)?).map_err(to_sentence)
    }

    /// Deletes one of them for good, or all without an `id`.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when one can't be deleted. Others can be gone then.
    pub fn delete(&self, id: Option<u64>) -> Result<(), String> {
        let deleted = match id {
            Some(id) => vec![self.find(id)?],
            None => self.store.list(&self.path).map_err(to_sentence)?,
        };
        info!(count = deleted.len(), "Deletes earlier versions");
        let mut deleted = deleted.iter();
        deleted
            .try_for_each(|backup| self.store.remove(backup))
            .map_err(to_sentence)
    }

    /// Finds one of them.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when it is gone.
    fn find(&self, id: u64) -> Result<Backup, String> {
        let mut backups = self
            .store
            .list(&self.path)
            .map_err(to_sentence)?
            .into_iter();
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

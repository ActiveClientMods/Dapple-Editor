//! Keeps earlier versions of files.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::file_system::FileSystem;
use crate::reason::Reason;

/// How many backups of a file are kept besides the first one, if nobody chose another number.
const KEPT: usize = 10;

/// What the name of the first backup of a file starts with. Only the user can remove it.
const FIRST: &str = "first-";

/// The end of the name of a backup when the file has none. All backups had it once, so it always counts.
const ENDING: &str = "json";

/// What is added to the name of a backup while it is being written.
///
/// A crash at that moment leaves a file with this ending. It isn't listed, so nobody can restore
/// half of a file.
const UNFINISHED: &str = ".tmp";

/// An earlier version of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    /// Where the backup is.
    path: PathBuf,
    /// When it was made, in milliseconds since 1970.
    milliseconds: u64,
    /// Whether it is the version from before the first change.
    is_first: bool,
}

impl Backup {
    /// Reads the name of a file in the folder of `file`. `None` for a file that is no backup.
    fn from_name(folder: &Path, file: &Path, name: &str) -> Option<Self> {
        let (time, ending) = name.rsplit_once('.')?;
        if ending != ENDING && ending != ending_of(file) {
            return None;
        }
        let (is_first, time) = match time.strip_prefix(FIRST) {
            Some(time) => (true, time),
            None => (false, time),
        };
        Some(Self {
            path: folder.join(name),
            milliseconds: time.parse().ok()?,
            is_first,
        })
    }

    /// Where the backup is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// When the backup was made.
    #[must_use]
    pub fn time(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(self.milliseconds)
    }

    /// The same time in milliseconds since 1970. No two backups of a file have the same.
    #[must_use]
    pub fn milliseconds(&self) -> u64 {
        self.milliseconds
    }

    /// Whether this is the version from before the first change.
    #[must_use]
    pub fn is_first(&self) -> bool {
        self.is_first
    }
}

/// The backups of all files, in one folder that belongs to the app.
///
/// They aren't next to the files, as a program might read everything in its settings folder.
pub struct Backups<'files> {
    /// Reads and writes the backups.
    files: &'files dyn FileSystem,
    /// Holds one folder for each file.
    folder: PathBuf,
    /// How many backups of a file are kept besides the first one.
    kept: usize,
}

impl<'files> Backups<'files> {
    /// Uses this folder, which doesn't have to exist yet.
    #[must_use]
    pub fn new(files: &'files dyn FileSystem, folder: PathBuf) -> Self {
        Self {
            files,
            folder,
            kept: KEPT,
        }
    }

    /// Keeps another number of backups of each file besides the first one.
    #[must_use]
    pub fn keeping(self, kept: usize) -> Self {
        Self { kept, ..self }
    }

    /// The backups of a file, the newest one first.
    ///
    /// # Errors
    ///
    /// Fails when the folder can't be read.
    pub fn list(&self, file: &Path) -> Result<Vec<Backup>, BackupError> {
        let folder = self.folder_for(file);
        let names = self
            .files
            .file_names(&folder)
            .map_err(|error| BackupError::List(error.into()))?;
        let mut backups: Vec<_> = names
            .iter()
            .filter_map(|name| Backup::from_name(&folder, file, name))
            .collect();
        backups.sort_by_key(|backup| std::cmp::Reverse(backup.milliseconds));
        Ok(backups)
    }

    /// The content of a backup.
    ///
    /// # Errors
    ///
    /// Fails when the backup can't be read.
    pub fn read(&self, backup: &Backup) -> Result<Vec<u8>, BackupError> {
        self.files
            .read(&backup.path)
            .map_err(|error| BackupError::Read(error.into()))
    }

    /// Keeps a version of a file and reads it back to be sure.
    ///
    /// Makes no second copy if the newest backup already has the same content.
    ///
    /// # Errors
    ///
    /// Fails when the backup can't be written, or reads back differently.
    pub fn add(&self, file: &Path, content: &[u8], now: SystemTime) -> Result<Backup, BackupError> {
        let backups = self.list(file)?;
        if let Some(newest) = backups.first()
            && self.read(newest).is_ok_and(|kept| kept == content)
        {
            return Ok(newest.clone());
        }

        let folder = self.folder_for(file);
        let write_error = |error: io::Error| BackupError::Write(error.into());
        self.files.create_folder(&folder).map_err(write_error)?;
        let prefix = if backups.is_empty() { FIRST } else { "" };
        // The clock can be behind the newest backup, which must still come first in the list
        let newest = backups.first().map_or(0, |backup| backup.milliseconds + 1);
        let milliseconds = milliseconds_since_1970(now).max(newest);
        let ending = ending_of(file);
        let backup = Backup {
            path: folder.join(format!("{prefix}{milliseconds}.{ending}")),
            milliseconds,
            is_first: backups.is_empty(),
        };
        let unfinished = folder.join(format!("{prefix}{milliseconds}.{ending}{UNFINISHED}"));
        let result = self.write(&unfinished, &backup, content);
        if result.is_err() {
            // The first error says more than one about the leftover, which isn't listed anyway
            let _ = self.files.remove(&unfinished);
        }
        result.map(|()| backup)
    }

    /// Writes a backup under another name first, reads it back and only then gives it its name.
    fn write(&self, unfinished: &Path, backup: &Backup, content: &[u8]) -> Result<(), BackupError> {
        let write_error = |error: io::Error| BackupError::Write(error.into());
        self.files
            .create(unfinished, content)
            .map_err(write_error)?;
        let written = self
            .files
            .read(unfinished)
            .map_err(|error| BackupError::Read(error.into()))?;
        if written != content {
            return Err(BackupError::Different);
        }
        self.files
            .rename(unfinished, &backup.path)
            .map_err(write_error)
    }

    /// Removes the oldest backups of a file. The first one and the last few always stay.
    ///
    /// # Errors
    ///
    /// Fails when a backup can't be removed.
    pub fn remove_old(&self, file: &Path) -> Result<(), BackupError> {
        let backups = self.list(file)?;
        let mut old = backups
            .iter()
            .filter(|backup| !backup.is_first)
            .skip(self.kept);
        old.try_for_each(|backup| self.remove(backup))
    }

    /// Removes a backup for good, also the first one of a file.
    ///
    /// # Errors
    ///
    /// Fails when it can't be removed.
    pub fn remove(&self, backup: &Backup) -> Result<(), BackupError> {
        self.files
            .remove(&backup.path)
            .map_err(|error| BackupError::Remove(error.into()))
    }

    /// The folder for the backups of a file. Its name is the path, so that people can find it.
    fn folder_for(&self, file: &Path) -> PathBuf {
        let mut name = String::new();
        // Windows doesn't tell upper and lower case apart
        for character in file.to_string_lossy().to_lowercase().chars() {
            match character {
                '\\' | '/' => name.push_str("%5c"),
                ':' => name.push_str("%3a"),
                '%' => name.push_str("%25"),
                '?' => name.push_str("%3f"),
                other => name.push(other),
            }
        }
        self.folder.join(name)
    }
}

/// The end of the names of the backups of a file. It is the one of the file, so that a text editor knows it.
fn ending_of(file: &Path) -> String {
    let ending = file
        .extension()
        .map(|ending| ending.to_string_lossy().to_lowercase());
    // The one of an unfinished backup would hide all of them
    ending
        .filter(|ending| ending != "tmp")
        .unwrap_or_else(|| ENDING.to_owned())
}

/// The time as it is used in the names of backups.
fn milliseconds_since_1970(time: SystemTime) -> u64 {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}

/// What can go wrong with backups.
#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    /// The folder with the backups can't be read.
    #[error("The list of backups can't be read. {0}")]
    List(Reason),
    /// A backup can't be read.
    #[error("The backup can't be read. {0}")]
    Read(Reason),
    /// A new backup can't be written.
    #[error("The backup can't be written. {0}")]
    Write(Reason),
    /// A new backup has other content than it should.
    #[error("The backup reads back differently from what was written. Check the disk for errors.")]
    Different,
    /// A backup can't be removed.
    #[error("A backup can't be deleted. {0}")]
    Remove(Reason),
}

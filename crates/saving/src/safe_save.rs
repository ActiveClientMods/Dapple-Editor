//! The steps that replace a file.

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::backups::{Backup, BackupError, Backups};
use crate::file_system::FileSystem;
use crate::reason::Reason;

/// How many moments a save waits for another program that uses the file. Together they are about a second.
const MOMENTS: usize = 20;

/// A file and the content it had when it was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedFile {
    /// The path that was chosen. It can be a symbolic link.
    path: PathBuf,
    /// The content that was read, byte for byte.
    content: Vec<u8>,
}

impl OpenedFile {
    /// Where the file is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The content that was read.
    #[must_use]
    pub fn content(&self) -> &[u8] {
        &self.content
    }
}

/// How a file on the disk compares with what was read earlier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiskState {
    /// The content is still the same.
    Same,
    /// Another program wrote other content.
    Changed,
    /// The file is gone.
    Missing,
}

/// What a successful save did.
#[derive(Debug)]
pub struct Saved {
    /// The file with its new content, as the base for the next save.
    pub file: OpenedFile,
    /// The version from before.
    pub backup: Backup,
    /// Files that are left over and couldn't be removed. The new content is saved all the same.
    pub leftovers: Vec<Leftover>,
}

/// A file that nobody needs any more and that couldn't be removed.
#[derive(Debug, thiserror::Error)]
pub enum Leftover {
    /// The temporary file next to the original.
    #[error("The temporary file \"{path}\" can't be removed. {reason}")]
    Candidate {
        /// The file that can be deleted.
        path: PathBuf,
        /// What Windows reported.
        reason: Reason,
    },
    /// An old backup.
    #[error("{0}")]
    Backup(BackupError),
}

/// Looks at a finished temporary file before it replaces the original.
///
/// An error is a sentence for the person, and the original then stays as it is.
pub type CheckCandidate<'check> = &'check dyn Fn(&Path) -> Result<(), String>;

/// Replaces files without ever leaving half of one.
pub struct SafeSave<'files> {
    /// Reads and writes the files.
    files: &'files dyn FileSystem,
    /// Where earlier versions go.
    backups: &'files Backups<'files>,
}

impl<'files> SafeSave<'files> {
    /// Uses this file system, and this place for the backups.
    #[must_use]
    pub fn new(files: &'files dyn FileSystem, backups: &'files Backups<'files>) -> Self {
        Self { files, backups }
    }

    /// Reads a file and remembers its content to notice changes by others.
    ///
    /// # Errors
    ///
    /// Fails when the file doesn't exist or can't be read.
    pub fn open(&self, path: &Path) -> Result<OpenedFile, SaveError> {
        let content = self
            .files
            .read(path)
            .map_err(|error| SaveError::Unreadable(error.into()))?;
        Ok(OpenedFile {
            path: path.to_owned(),
            content,
        })
    }

    /// Compares a file on the disk with what was read earlier.
    ///
    /// # Errors
    ///
    /// Fails when the file exists but can't be read.
    pub fn compare(&self, file: &OpenedFile) -> Result<DiskState, SaveError> {
        match self.files.read(&file.path) {
            Ok(content) if content == file.content => Ok(DiskState::Same),
            Ok(_) => Ok(DiskState::Changed),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(DiskState::Missing),
            Err(error) => Err(SaveError::Unreadable(error.into())),
        }
    }

    /// Replaces the content of a file.
    ///
    /// The backup is on the disk before anything else changes. Between the last comparison and the
    /// replacement a few milliseconds remain in which another program could write.
    ///
    /// # Errors
    ///
    /// Fails at the first problem. Except for [`SaveError::Overwrite`] and [`SaveError::Moved`] the
    /// file is then exactly as before.
    pub fn save(
        &self,
        file: &OpenedFile,
        content: &[u8],
        check: CheckCandidate,
        now: SystemTime,
    ) -> Result<Saved, SaveError> {
        self.expect_unchanged(file)?;
        let target = self
            .files
            .follow_link(&file.path)
            .map_err(|error| SaveError::Unreadable(error.into()))?;
        let backup = self
            .backups
            .add(&file.path, &file.content, now)
            .map_err(SaveError::Backup)?;

        let candidate = candidate_path(&target, now);
        let created = self.files.create(&candidate, content);
        if let Err(error) = &created
            && error.kind() == io::ErrorKind::AlreadyExists
        {
            // Somebody else's file must not be removed below
            return Err(SaveError::NameTaken(candidate));
        }
        let result = created
            .map_err(|error| SaveError::Candidate(error.into()))
            .and_then(|()| check(&candidate).map_err(SaveError::Rejected))
            .and_then(|()| {
                self.when_not_in_use(|| {
                    self.expect_unchanged(file)?;
                    self.put_in_place(file, &target, &candidate, content, &backup)
                })
            });
        let leftover = match &result {
            // The new content is only in the temporary file
            Err(SaveError::Moved { .. }) => None,
            _ => self.remove_candidate(candidate),
        };
        if let Err(error) = result {
            return Err(match leftover {
                Some(leftover) => SaveError::WithLeftover(Box::new(error), leftover),
                None => error,
            });
        }

        let old_backup = self.backups.remove_old(&file.path).err();
        Ok(Saved {
            file: OpenedFile {
                path: file.path.clone(),
                content: content.to_owned(),
            },
            backup,
            leftovers: leftover
                .into_iter()
                .chain(old_backup.map(Leftover::Backup))
                .collect(),
        })
    }

    /// Tries a step again for a while, as long as only another program is in the way.
    ///
    /// Virus scanners and search indexes open a file for a moment after it was written. The step has to compare
    /// the file each time, as the other program may also be one that writes.
    fn when_not_in_use(&self, step: impl Fn() -> Result<(), SaveError>) -> Result<(), SaveError> {
        for _ in 0..MOMENTS {
            match step() {
                Err(SaveError::Replace(reason) | SaveError::Unreadable(reason))
                    if reason.is_in_use() =>
                {
                    self.files.wait();
                }
                result => return result,
            }
        }
        step()
    }

    /// Stops when another program wrote to the file or removed it.
    fn expect_unchanged(&self, file: &OpenedFile) -> Result<(), SaveError> {
        match self.compare(file)? {
            DiskState::Same => Ok(()),
            DiskState::Changed => Err(SaveError::ChangedOnDisk),
            DiskState::Missing => Err(SaveError::Missing),
        }
    }

    /// Makes the new content the content of the file.
    fn put_in_place(
        &self,
        file: &OpenedFile,
        target: &Path,
        candidate: &Path,
        content: &[u8],
        backup: &Backup,
    ) -> Result<(), SaveError> {
        let has_other_names = self
            .files
            .has_other_names(target)
            .map_err(|error| SaveError::Replace(error.into()))?;
        if has_other_names {
            // Replacing would cut the file off from its other names
            return self.files.overwrite(target, content).map_err(|error| {
                if matches!(self.compare(file), Ok(DiskState::Same)) {
                    SaveError::Replace(error.into())
                } else {
                    SaveError::Overwrite {
                        backup: backup.path().to_owned(),
                        reason: error.into(),
                    }
                }
            });
        }
        self.files.replace(target, candidate).map_err(|error| {
            let is_gone = self
                .files
                .read(target)
                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound);
            if is_gone {
                SaveError::Moved {
                    candidate: candidate.to_owned(),
                    reason: error.into(),
                }
            } else {
                SaveError::Replace(error.into())
            }
        })
    }

    /// Removes the temporary file if it is still there. After a replacement it is not.
    fn remove_candidate(&self, path: PathBuf) -> Option<Leftover> {
        match self.files.remove(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Some(Leftover::Candidate {
                path,
                reason: error.into(),
            }),
            _ => None,
        }
    }
}

/// The name of the temporary file. It has to be in the same folder to replace the original.
fn candidate_path(target: &Path, now: SystemTime) -> PathBuf {
    let since = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    target.with_file_name(format!("{name}.{}.tmp", since.as_nanos()))
}

/// Why a file was not saved.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// The file can't be read.
    #[error("The file can't be read. {0}")]
    Unreadable(Reason),
    /// The file is gone.
    #[error(
        "The file isn't there any more, so nothing was saved. Put it back or open another one."
    )]
    Missing,
    /// Another program wrote to the file.
    #[error(
        "Another program changed the file, so nothing was saved. Choose what to do with your changes."
    )]
    ChangedOnDisk,
    /// The backup failed. Without one nothing is changed.
    #[error("Nothing was saved, as there would be no way back. {0}")]
    Backup(BackupError),
    /// The temporary file can't be written.
    #[error("Nothing was saved, as no new file can be written next to it. {0}")]
    Candidate(Reason),
    /// There is already a file with the name of the temporary file.
    #[error("Nothing was saved, as there is already a file \"{0}\". Try again.")]
    NameTaken(PathBuf),
    /// The check of the temporary file found a problem.
    #[error("Nothing was saved. {0}")]
    Rejected(String),
    /// The original can't be replaced. It is as before.
    #[error("Nothing was saved, as the file can't be replaced. {0}")]
    Replace(Reason),
    /// Windows removed the original and couldn't rename the new file.
    #[error(
        "The new content is saved, but under the name \"{candidate}\". Rename that file to the name of your own. {reason}"
    )]
    Moved {
        /// The file with the new content.
        candidate: PathBuf,
        /// What Windows reported.
        reason: Reason,
    },
    /// A file with several names could only be written in part.
    #[error(
        "The file may be incomplete now. Restore the backup \"{backup}\" before you use it. {reason}"
    )]
    Overwrite {
        /// The complete version from before.
        backup: PathBuf,
        /// What Windows reported.
        reason: Reason,
    },
    /// A save failed, and the temporary file is still there.
    #[error("{0} {1}")]
    WithLeftover(Box<SaveError>, Leftover),
}

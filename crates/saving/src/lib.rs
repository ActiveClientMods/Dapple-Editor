//! Replaces a file safely, with a backup and a check for changes by others.
//!
//! [`SafeSave`] is the only way to write a settings file. It makes a backup, writes the new content
//! to a temporary file and only then replaces the original. A crash leaves the old file or the new
//! one, and never half of one.
//!
//! This crate knows nothing about what is in the files.

mod backups;
mod file_system;
mod reason;
mod safe_save;
mod whole_file;
mod windows_files;

pub use backups::{Backup, BackupError, Backups};
pub use file_system::FileSystem;
pub use reason::Reason;
pub use safe_save::{CheckCandidate, DiskState, Leftover, OpenedFile, SafeSave, SaveError, Saved};
pub use whole_file::write_whole;
pub use windows_files::WindowsFiles;

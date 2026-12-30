//! The same steps with real files.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

mod support;

use std::fs;
use std::os::windows::fs::{OpenOptionsExt, symlink_file};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, SystemTime};

use saving::{Backups, FileSystem, OpenedFile, SafeSave, SaveError, Saved, WindowsFiles};
use tempfile::TempDir;

/// A folder with a settings file. It goes away with this value.
struct Folder {
    /// The folder.
    folder: TempDir,
    /// The settings file.
    file: PathBuf,
}

impl Folder {
    /// Creates the folder and a file with the content `old`.
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("sett\u{ef}ngs.json");
        fs::write(&file, "old").unwrap();
        Self { folder, file }
    }

    /// Opens the settings file.
    fn open(&self) -> OpenedFile {
        let backups = Backups::new(&WindowsFiles, self.folder.path().join("backups"));
        SafeSave::new(&WindowsFiles, &backups)
            .open(&self.file)
            .unwrap()
    }

    /// Saves `new` into the settings file.
    fn save(&self) -> Result<Saved, SaveError> {
        let file = self.open();
        let backups = Backups::new(&WindowsFiles, self.folder.path().join("backups"));
        SafeSave::new(&WindowsFiles, &backups).save(&file, b"new", &|_| Ok(()), SystemTime::now())
    }

    /// The names of the files next to the settings file.
    fn names(&self) -> Vec<String> {
        WindowsFiles.file_names(self.folder.path()).unwrap()
    }
}

#[test]
fn given_a_real_file_when_it_is_saved_then_only_the_file_and_its_backup_are_there() {
    let folder = Folder::new();
    let saved = folder.save().unwrap();
    assert_eq!(fs::read(&folder.file).unwrap(), b"new");
    assert_eq!(fs::read(saved.backup.path()).unwrap(), b"old");
    assert_eq!(folder.names(), ["sett\u{ef}ngs.json"]);
    assert!(saved.leftovers.is_empty());
}

#[test]
fn given_a_read_only_file_when_it_is_saved_then_it_stays_and_the_reason_is_told() {
    let folder = Folder::new();
    let writable = fs::metadata(&folder.file).unwrap().permissions();
    let mut read_only = writable.clone();
    read_only.set_readonly(true);
    fs::set_permissions(&folder.file, read_only).unwrap();

    let error = folder.save().unwrap_err();
    fs::set_permissions(&folder.file, writable).unwrap();
    assert!(matches!(error, SaveError::Replace(_)), "{error:?}");
    assert!(error.to_string().contains("write-protected"), "{error}");
    assert_eq!(fs::read(&folder.file).unwrap(), b"old");
    assert_eq!(folder.names().len(), 1);
}

#[test]
fn given_a_file_in_use_when_it_is_saved_then_it_stays_and_the_reason_is_told() {
    const SHARE_READ: u32 = 1;
    let folder = Folder::new();
    let in_use = fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .open(&folder.file)
        .unwrap();
    let error = folder.save().unwrap_err();
    drop(in_use);
    assert!(
        error.to_string().contains("Another program is using it"),
        "{error}"
    );
    assert_eq!(fs::read(&folder.file).unwrap(), b"old");
    assert_eq!(folder.names().len(), 1);
}

#[test]
fn given_a_file_in_use_for_a_moment_when_it_is_saved_then_it_has_the_new_content() {
    const SHARE_READ: u32 = 1;
    let folder = Folder::new();
    let in_use = fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .open(&folder.file)
        .unwrap();
    let other_program = thread::spawn(move || {
        thread::sleep(Duration::from_millis(200));
        drop(in_use);
    });
    folder.save().unwrap();
    other_program.join().unwrap();
    assert_eq!(fs::read(&folder.file).unwrap(), b"new");
    assert_eq!(folder.names().len(), 1);
}

#[test]
fn given_a_real_symbolic_link_when_it_is_saved_then_it_stays_a_link() {
    let folder = Folder::new();
    let target = folder.folder.path().join("target.json");
    fs::rename(&folder.file, &target).unwrap();
    symlink_file(&target, &folder.file).unwrap();
    folder.save().unwrap();
    assert!(fs::symlink_metadata(&folder.file).unwrap().is_symlink());
    assert_eq!(fs::read(&target).unwrap(), b"new");
}

#[test]
fn given_a_real_file_with_two_names_when_it_is_saved_then_both_show_the_new_content() {
    let folder = Folder::new();
    let other = folder.folder.path().join("other.json");
    fs::hard_link(&folder.file, &other).unwrap();
    folder.save().unwrap();
    assert_eq!(fs::read(&folder.file).unwrap(), b"new");
    assert_eq!(fs::read(&other).unwrap(), b"new");
}

#[test]
fn given_a_hidden_file_when_it_is_saved_then_it_stays_hidden() {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN: u32 = 2;
    let folder = Folder::new();
    fs::remove_file(&folder.file).unwrap();
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true).attributes(HIDDEN);
    std::io::Write::write_all(&mut options.open(&folder.file).unwrap(), b"old").unwrap();
    folder.save().unwrap();
    let attributes = fs::metadata(&folder.file).unwrap().file_attributes();
    assert_eq!(attributes & HIDDEN, HIDDEN);
}

#[test]
fn given_a_file_name_that_exists_when_it_is_created_then_the_old_file_stays() {
    let folder = Folder::new();
    let error = WindowsFiles.create(&folder.file, b"new").unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&folder.file).unwrap(), b"old");
}

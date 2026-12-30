//! Which backups are made, kept and removed.

mod support;

use std::path::Path;

use saving::{Backups, SafeSave};
use support::{BACKUPS, FILE, MemoryFiles, at, open, save};

#[test]
fn given_many_saves_when_old_backups_are_removed_then_the_first_and_the_last_ten_stay() {
    let files = MemoryFiles::with_settings("0");
    for number in 1..=20 {
        save(&files, &open(&files), &number.to_string(), at(number)).unwrap();
    }
    let expected: Vec<_> = [0]
        .into_iter()
        .chain(10..20)
        .map(|n| n.to_string())
        .collect();
    assert_eq!(files.backups(), expected);
}

#[test]
fn given_another_limit_when_old_backups_are_removed_then_the_first_and_that_many_stay() {
    let files = MemoryFiles::with_settings("0");
    for number in 1..=8 {
        save(&files, &open(&files), &number.to_string(), at(number)).unwrap();
    }
    let backups = Backups::new(&files, BACKUPS.into()).keeping(2);
    backups.remove_old(Path::new(FILE)).unwrap();
    assert_eq!(files.backups(), ["0", "6", "7"]);
}

#[test]
fn given_a_file_when_a_backup_is_restored_then_that_can_be_undone_too() {
    let files = MemoryFiles::with_settings("one");
    save(&files, &open(&files), "two", at(1)).unwrap();
    let backups = Backups::new(&files, BACKUPS.into());

    let before = backups.list(Path::new(FILE)).unwrap().remove(0);
    let content = String::from_utf8(backups.read(&before).unwrap()).unwrap();
    save(&files, &open(&files), &content, at(2)).unwrap();
    assert_eq!(files.get(FILE).unwrap(), "one");

    let newest = backups.list(Path::new(FILE)).unwrap().remove(0);
    assert_eq!(backups.read(&newest).unwrap(), b"two");
}

#[test]
fn given_the_newest_backup_is_the_same_when_another_one_is_due_then_no_copy_is_made() {
    let files = MemoryFiles::with_settings("one");
    save(&files, &open(&files), "two", at(1)).unwrap();
    files.put(FILE, "one");
    save(&files, &open(&files), "three", at(2)).unwrap();
    assert_eq!(files.backups(), ["one"]);
}

#[test]
fn given_a_clock_that_was_set_back_when_backups_are_listed_then_the_newest_is_still_first() {
    let files = MemoryFiles::with_settings("one");
    save(&files, &open(&files), "two", at(1000)).unwrap();
    save(&files, &open(&files), "three", at(5)).unwrap();
    assert_eq!(files.backups(), ["one", "two"]);
}

#[test]
fn given_two_files_when_both_are_saved_then_each_has_its_own_backups() {
    let files = MemoryFiles::with_settings("one");
    save(&files, &open(&files), "two", at(1)).unwrap();
    let backups = Backups::new(&files, BACKUPS.into());
    let other = Path::new(r"C:\config%5c\settings.json");
    assert_eq!(backups.list(other).unwrap(), []);
    assert_eq!(
        backups
            .list(Path::new(r"c:\CONFIG\Settings.json"))
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn given_other_files_in_the_folder_when_backups_are_listed_then_they_are_left_alone() {
    let files = MemoryFiles::with_settings("one");
    let saved = save(&files, &open(&files), "two", at(1)).unwrap();
    let folder = saved
        .backup
        .path()
        .parent()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    for name in ["notes.txt", "first-.json", "5.json.tmp", "x5.json"] {
        files.put(&format!(r"{folder}\{name}"), "other");
    }
    assert_eq!(files.backups(), ["one"]);
}

#[test]
fn given_a_script_when_a_backup_is_made_then_its_name_ends_like_the_one_of_the_script() {
    let script = Path::new(r"C:\config\komorebi.ahk");
    let files = MemoryFiles::with_settings("{}");
    files.put(script.to_str().unwrap(), "one");
    let backups = Backups::new(&files, BACKUPS.into());
    let safe = SafeSave::new(&files, &backups);
    let opened = safe.open(script).unwrap();
    let saved = safe.save(&opened, b"two", &|_| Ok(()), at(1)).unwrap();
    assert!(saved.backup.path().ends_with("first-1000.ahk"));
    assert_eq!(backups.list(script).unwrap(), [saved.backup]);
}

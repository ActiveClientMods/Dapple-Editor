//! What a save does step by step, and what is left when a step fails.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

mod support;

use std::cell::Cell;
use std::io::ErrorKind;
use std::path::Path;

use saving::{Backups, DiskState, Leftover, SafeSave, SaveError};
use support::{BACKUPS, FILE, MemoryFiles, Trouble, at, open, save};

const OLD: &str = "{ \"old\": true }";
const NEW: &str = "{ \"new\": true, \"longer\": true }";

/// All steps of a save that goes well.
fn count_steps(prepare: fn(&MemoryFiles)) -> usize {
    let files = MemoryFiles::with_settings(OLD);
    prepare(&files);
    let file = open(&files);
    let before = files.steps().len();
    save(&files, &file, NEW, at(1)).unwrap();
    files.steps().len() - before
}

#[test]
fn given_a_file_when_it_is_saved_then_it_has_the_new_content_and_a_backup_of_the_old_one() {
    let files = MemoryFiles::with_settings(OLD);
    let saved = save(&files, &open(&files), NEW, at(1)).unwrap();

    assert_eq!(files.get(FILE).unwrap(), NEW);
    assert_eq!(files.backups(), [OLD]);
    assert_eq!(files.paths().len(), 2, "no temporary file may stay");
    assert_eq!(saved.file.content(), NEW.as_bytes());
    assert!(saved.backup.is_first());
    assert!(saved.leftovers.is_empty());
}

#[test]
fn given_a_save_when_it_runs_then_the_backup_is_finished_before_the_file_changes() {
    let files = MemoryFiles::with_settings(OLD);
    let file = open(&files);
    save(&files, &file, NEW, at(1)).unwrap();
    let steps = files.steps();
    let backup = steps.iter().position(|step| *step == "rename").unwrap();
    let replace = steps.iter().position(|step| *step == "replace").unwrap();
    assert!(backup < replace);
    assert!(!steps.contains(&"overwrite"));
}

#[test]
fn given_a_crash_at_any_step_when_the_app_starts_again_then_no_content_is_lost() {
    let steps = count_steps(|_| {});
    assert!(steps > 10, "only {steps} steps were seen");
    for step in 0..steps {
        let files = MemoryFiles::with_settings(OLD);
        let file = open(&files);
        files.plan(Trouble {
            step,
            kind: ErrorKind::Other,
            is_crash: true,
        });
        let _ = save(&files, &file, NEW, at(1));
        files.recover();

        let content = files.get(FILE).unwrap();
        assert!(content == OLD || content == NEW, "step {step}: {content}");
        for backup in files.backups() {
            assert_eq!(backup, OLD, "step {step}");
        }
        if content == NEW {
            assert_eq!(files.backups(), [OLD], "step {step}");
        }
        // The next save works, and the first version is still the first backup
        save(&files, &open(&files), "{}", at(2)).unwrap();
        assert_eq!(files.get(FILE).unwrap(), "{}");
        assert_eq!(files.backups()[0], OLD, "step {step}");
    }
}

#[test]
fn given_an_error_at_any_step_when_a_file_is_saved_then_the_answer_says_what_happened() {
    let kinds = [
        ErrorKind::StorageFull,
        ErrorKind::PermissionDenied,
        ErrorKind::Other,
    ];
    for step in 0..count_steps(|_| {}) {
        for kind in kinds {
            let files = MemoryFiles::with_settings(OLD);
            let file = open(&files);
            files.plan(Trouble {
                step,
                kind,
                is_crash: false,
            });
            let result = save(&files, &file, NEW, at(1));
            files.recover();
            let expected = if result.is_ok() { NEW } else { OLD };
            assert_eq!(
                files.get(FILE).unwrap(),
                expected,
                "step {step}: {result:?}"
            );
            if result.is_err() {
                let only_backups = files
                    .paths()
                    .iter()
                    .all(|path| path == Path::new(FILE) || path.starts_with(BACKUPS));
                assert!(only_backups, "step {step} left a temporary file");
            }
        }
    }
}

#[test]
fn given_a_crash_at_any_step_when_the_file_has_two_names_then_a_backup_has_the_old_content() {
    let two_names = |files: &MemoryFiles| files.add_other_name(FILE);
    for step in 0..count_steps(two_names) {
        let files = MemoryFiles::with_settings(OLD);
        two_names(&files);
        let file = open(&files);
        files.plan(Trouble {
            step,
            kind: ErrorKind::Other,
            is_crash: true,
        });
        let _ = save(&files, &file, NEW, at(1));
        files.recover();
        if files.get(FILE).unwrap() != OLD {
            assert_eq!(files.backups(), [OLD], "step {step}");
        }
    }
}

#[test]
fn given_a_file_with_two_names_when_it_is_saved_then_it_is_not_replaced() {
    let files = MemoryFiles::with_settings(OLD);
    files.add_other_name(FILE);
    save(&files, &open(&files), NEW, at(1)).unwrap();
    assert_eq!(files.get(FILE).unwrap(), NEW);
    assert!(!files.steps().contains(&"replace"));
    assert_eq!(files.paths().len(), 2);
}

#[test]
fn given_a_file_with_two_names_when_writing_stops_halfway_then_the_error_names_the_backup() {
    let files = MemoryFiles::with_settings(OLD);
    files.add_other_name(FILE);
    let file = open(&files);
    save(&files, &file, NEW, at(1)).unwrap();
    let overwrite = files.steps().iter().position(|step| *step == "overwrite");

    let files = MemoryFiles::with_settings(OLD);
    files.add_other_name(FILE);
    files.plan(Trouble {
        step: overwrite.unwrap(),
        kind: ErrorKind::StorageFull,
        is_crash: false,
    });
    let error = save(&files, &open(&files), NEW, at(1)).unwrap_err();
    let SaveError::Overwrite { backup, .. } = &error else {
        panic!("{error:?}");
    };
    assert_eq!(files.get(backup.to_str().unwrap()).unwrap(), OLD);
    assert!(error.to_string().contains("Restore the backup"));
}

#[test]
fn given_windows_loses_the_original_when_it_is_replaced_then_the_new_file_stays_and_is_named() {
    let files = MemoryFiles::with_settings(OLD);
    let file = open(&files);
    save(&files, &file, NEW, at(1)).unwrap();
    let replace = files.steps().iter().position(|step| *step == "replace");

    let files = MemoryFiles::with_settings(OLD);
    files.lose_original_when_replacing();
    files.plan(Trouble {
        step: replace.unwrap(),
        kind: ErrorKind::Other,
        is_crash: false,
    });
    let error = save(&files, &open(&files), NEW, at(1)).unwrap_err();
    let SaveError::Moved { candidate, .. } = &error else {
        panic!("{error:?}");
    };
    assert_eq!(files.get(candidate.to_str().unwrap()).unwrap(), NEW);
    assert!(error.to_string().contains(candidate.to_str().unwrap()));
}

#[test]
fn given_another_program_wrote_when_the_file_is_saved_then_its_content_stays() {
    let files = MemoryFiles::with_settings(OLD);
    let file = open(&files);
    let opening = files.steps().len();
    save(&files, &file, NEW, at(1)).unwrap();
    let steps = files.steps().split_off(opening);
    let replace = steps.iter().position(|step| *step == "replace").unwrap();
    let last_comparison = steps[..replace]
        .iter()
        .rposition(|step| *step == "read")
        .unwrap();
    assert!(replace - last_comparison <= 2, "{steps:?}");

    for step in 0..=last_comparison {
        let files = MemoryFiles::with_settings(OLD);
        let file = open(&files);
        files.let_others_write(files.steps().len() + step, Some("theirs"));
        let result = save(&files, &file, NEW, at(1));
        assert!(
            matches!(result, Err(SaveError::ChangedOnDisk)),
            "step {step}: {result:?}"
        );
        assert_eq!(files.get(FILE).unwrap(), "theirs", "step {step}");
    }
}

#[test]
fn given_another_program_uses_the_file_for_a_moment_when_it_is_saved_then_the_save_waits() {
    let files = MemoryFiles::with_settings(OLD);
    let file = open(&files);
    files.let_others_use(3);
    let saved = save(&files, &file, NEW, at(1)).unwrap();
    assert_eq!(files.get(FILE).unwrap(), NEW);
    assert!(saved.leftovers.is_empty());
    let waits = files.steps().iter().filter(|step| **step == "wait").count();
    assert_eq!(waits, 3);
}

#[test]
fn given_another_program_writes_while_a_save_waits_when_it_goes_on_then_their_content_stays() {
    let start = || {
        let files = MemoryFiles::with_settings(OLD);
        let file = open(&files);
        files.let_others_use(1);
        (files, file)
    };
    let (files, file) = start();
    save(&files, &file, NEW, at(1)).unwrap();
    let wait = files.steps().iter().position(|step| *step == "wait");

    let (files, file) = start();
    files.let_others_write(wait.unwrap(), Some("theirs"));
    let result = save(&files, &file, NEW, at(1));
    assert!(
        matches!(result, Err(SaveError::ChangedOnDisk)),
        "{result:?}"
    );
    assert_eq!(files.get(FILE).unwrap(), "theirs");
}

#[test]
fn given_another_program_keeps_using_the_file_when_it_is_saved_then_it_stays_and_this_is_told() {
    let files = MemoryFiles::with_settings(OLD);
    let file = open(&files);
    files.let_others_use(usize::MAX);
    let error = save(&files, &file, NEW, at(1)).unwrap_err();
    assert!(
        error.to_string().contains("Another program is using it"),
        "{error}"
    );
    assert_eq!(files.get(FILE).unwrap(), OLD);
}

#[test]
fn given_the_file_was_removed_when_it_is_saved_then_it_is_not_created_again() {
    let files = MemoryFiles::with_settings(OLD);
    let file = open(&files);
    files.let_others_write(files.steps().len(), None);
    let result = save(&files, &file, NEW, at(1));
    assert!(matches!(result, Err(SaveError::Missing)));
    assert_eq!(files.get(FILE), None);
}

#[test]
fn given_a_check_that_fails_when_a_file_is_saved_then_it_stays_and_the_reason_is_shown() {
    let files = MemoryFiles::with_settings(OLD);
    let file = open(&files);
    let backups = Backups::new(&files, BACKUPS.into());
    let seen = Cell::new(false);
    let check = |candidate: &Path| {
        seen.set(files.get(candidate.to_str().unwrap()).as_deref() == Some(NEW));
        assert_eq!(candidate.parent(), Path::new(FILE).parent());
        Err("The border width must be a whole number.".to_owned())
    };
    let error = SafeSave::new(&files, &backups)
        .save(&file, NEW.as_bytes(), &check, at(1))
        .unwrap_err();
    assert!(seen.get(), "the check must see the new content");
    assert_eq!(
        error.to_string(),
        "Nothing was saved. The border width must be a whole number."
    );
    assert_eq!(files.get(FILE).unwrap(), OLD);
    assert_eq!(files.paths().len(), 2);
}

#[test]
fn given_a_symbolic_link_when_it_is_saved_then_the_file_behind_it_changes() {
    let target = r"D:\dotfiles\komorebi.json";
    let files = MemoryFiles::default();
    files.put(target, OLD);
    files.link(FILE, target);
    save(&files, &open(&files), NEW, at(1)).unwrap();
    assert_eq!(files.get(target).unwrap(), NEW);
    assert_eq!(files.get(FILE), None, "the link must not become a file");
    assert_eq!(files.backups(), [OLD]);
}

#[test]
fn given_the_temporary_file_can_not_be_removed_when_a_save_fails_then_both_are_told() {
    let files = MemoryFiles::with_settings(OLD);
    let file = open(&files);
    let backups = Backups::new(&files, BACKUPS.into());
    let check = |_: &Path| {
        files.plan(Trouble {
            step: 0,
            kind: ErrorKind::PermissionDenied,
            is_crash: false,
        });
        Err("It is wrong.".to_owned())
    };
    let error = SafeSave::new(&files, &backups)
        .save(&file, NEW.as_bytes(), &check, at(1))
        .unwrap_err();
    assert!(matches!(
        error,
        SaveError::WithLeftover(_, Leftover::Candidate { .. })
    ));
    let text = error.to_string();
    assert!(
        text.starts_with("Nothing was saved. It is wrong. The temporary file"),
        "{text}"
    );
}

#[test]
fn given_an_opened_file_when_the_disk_is_compared_then_every_state_is_noticed() {
    let files = MemoryFiles::with_settings(OLD);
    let backups = Backups::new(&files, BACKUPS.into());
    let save = SafeSave::new(&files, &backups);
    let file = save.open(Path::new(FILE)).unwrap();
    assert_eq!(save.compare(&file).unwrap(), DiskState::Same);
    files.put(FILE, "theirs");
    assert_eq!(save.compare(&file).unwrap(), DiskState::Changed);
    files.let_others_write(files.steps().len(), None);
    assert_eq!(save.compare(&file).unwrap(), DiskState::Missing);
}

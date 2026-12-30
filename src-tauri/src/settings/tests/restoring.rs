//! Earlier versions of the file.

use super::*;
use crate::files::SaveOutcome;
use crate::files::comparison::LineKind;

/// Two versions of a file. Only their bytes count.
const FIRST: &str = "{\r\n\t\"a\": 1, // mine\r\n}";

/// Saves another value for "a", and returns the id of the version from before.
fn save(settings: &Settings, value: i64) -> u64 {
    set(settings, "a", json!(value));
    match settings.save().unwrap() {
        SaveOutcome::Saved { previous, .. } => previous,
        other => panic!("{other:?}"),
    }
}

/// A file that was saved twice.
mod given_earlier_versions {
    use super::*;

    #[test]
    fn when_they_are_listed_then_the_newest_comes_first_and_the_very_first_is_known() {
        let place = Place::with(FIRST);
        let settings = place.open();
        assert_eq!(settings.versions().unwrap().list(), Ok(Vec::new()));
        let first = save(&settings, 2);
        let second = save(&settings, 3);

        let listed = settings.versions().unwrap().list().unwrap();

        let listed: Vec<_> = listed.iter().map(|one| (one.id, one.is_first)).collect();
        assert_eq!(listed, [(second, false), (first, true)]);
    }

    #[test]
    fn when_one_is_compared_then_the_lines_that_would_change_are_shown() {
        let place = Place::with(FIRST);
        let settings = place.open();
        let first = save(&settings, 2);

        let parts = settings.compare_with_backup(first).unwrap();

        let added: Vec<_> = parts[0]
            .iter()
            .filter(|line| line.kind == LineKind::Added)
            .map(|line| line.text.as_str())
            .collect();
        assert_eq!(added, ["\t\"a\": 1, // mine"]);
    }

    #[test]
    fn when_one_is_deleted_then_only_the_others_are_left() {
        let place = Place::with(FIRST);
        let settings = place.open();
        let first = save(&settings, 2);
        let second = save(&settings, 3);

        settings.versions().unwrap().delete(Some(first)).unwrap();

        let left: Vec<_> = settings.versions().unwrap().list().unwrap();
        assert_eq!(left.iter().map(|one| one.id).collect::<Vec<_>>(), [second]);
        let again = settings
            .versions()
            .unwrap()
            .delete(Some(first))
            .unwrap_err();
        assert!(again.contains("isn't there any more"), "{again}");
    }

    #[test]
    fn when_all_are_deleted_then_the_file_stays_and_the_next_save_makes_a_first_one_again() {
        let place = Place::with(FIRST);
        let settings = place.open();
        save(&settings, 2);
        save(&settings, 3);
        let text = place.text();

        settings.versions().unwrap().delete(None).unwrap();

        assert_eq!(settings.versions().unwrap().list(), Ok(Vec::new()));
        assert_eq!(place.text(), text);
        save(&settings, 4);
        assert!(settings.versions().unwrap().list().unwrap()[0].is_first);
    }

    #[test]
    fn when_one_is_restored_then_the_file_has_its_bytes_and_the_newer_version_is_kept() {
        let place = Place::with(FIRST);
        let settings = place.open();
        let first = save(&settings, 2);
        let newer = place.text();

        let SaveOutcome::Saved {
            file,
            messages,
            previous,
        } = settings.restore(first).unwrap()
        else {
            panic!("It was not restored.");
        };

        assert_eq!(place.text(), FIRST);
        assert_eq!(file.text, FIRST);
        assert_eq!(
            messages,
            ["Restored. komorebi reads the file again by itself."]
        );
        settings.restore(previous).unwrap();
        assert_eq!(place.text(), newer);
    }

    #[test]
    fn when_the_file_changed_on_the_disk_then_nothing_is_overwritten() {
        let place = Place::with(FIRST);
        let settings = place.open();
        let first = save(&settings, 2);
        place.overwrite("{ \"theirs\": 1 }");
        assert_eq!(settings.restore(first), Ok(SaveOutcome::ChangedOnDisk));
        assert_eq!(place.text(), "{ \"theirs\": 1 }");
    }

    #[test]
    fn when_the_file_has_a_mistake_then_one_can_still_be_restored() {
        let place = Place::with(FIRST);
        let settings = place.open();
        let first = save(&settings, 2);
        place.overwrite("{ \"a\": ");
        settings.open(&place.path).unwrap();
        settings.restore(first).unwrap();
        assert_eq!(place.text(), FIRST);
    }

    #[test]
    fn when_komorebi_refuses_one_then_it_is_restored_anyway() {
        let place = Place::with("{ \"a\": \"refuse me\" }");
        let settings = place.open();
        let first = save(&settings, 2);
        settings.restore(first).unwrap();
        assert_eq!(place.text(), "{ \"a\": \"refuse me\" }");
    }

    #[test]
    fn when_one_is_gone_then_the_user_hears_about_it() {
        let place = Place::with(FIRST);
        let settings = place.open();
        let sentence = settings.restore(1).unwrap_err();
        assert!(sentence.contains("isn't there any more"), "{sentence}");
        assert_eq!(place.text(), FIRST);
    }
}

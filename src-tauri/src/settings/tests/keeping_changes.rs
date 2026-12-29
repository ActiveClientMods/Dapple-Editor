//! Changes that wait while somebody else writes to the file.

use super::*;
use crate::settings::save::{FileOnDisk, SaveOutcome};

/// Somebody else wrote to the file after it was opened.
mod given_a_file_that_changed_on_the_disk {
    use super::*;

    #[test]
    fn when_it_is_saved_then_nothing_is_overwritten() {
        let place = Place::with("{ \"a\": 1 }");
        let settings = place.open();
        set(&settings, "a", json!(5));
        assert_eq!(settings.compare_with_disk(), Ok(FileOnDisk::Same));
        place.overwrite("{ \"a\": 1, \"b\": 2 }");

        assert_eq!(settings.compare_with_disk(), Ok(FileOnDisk::Changed));
        assert_eq!(settings.save(), Ok(SaveOutcome::ChangedOnDisk));

        assert_eq!(place.text(), "{ \"a\": 1, \"b\": 2 }");
        assert!(settings.has_changes());
    }

    #[test]
    fn when_the_changes_are_made_again_then_both_are_saved() {
        let place = Place::with("{ \"a\": 1 }");
        let settings = place.open();
        set(&settings, "a", json!(5));
        place.overwrite("{ \"a\": 1, \"b\": 2 }");

        let reapplied = settings.reapply().unwrap();

        assert_eq!(reapplied.file.text, "{ \"a\": 5, \"b\": 2 }");
        assert_eq!(reapplied.lost, []);
        settings.save().unwrap();
        assert_eq!(place.text(), "{ \"a\": 5, \"b\": 2 }");
    }

    #[test]
    fn when_the_same_setting_changed_then_the_lost_change_is_named() {
        let place = Place::with("{ \"a\": 1 }");
        let settings = place.open();
        set(&settings, "a", json!(5));
        place.overwrite("{ \"a\": 9 }");

        let reapplied = settings.reapply().unwrap();

        assert_eq!(reapplied.file.text, "{ \"a\": 9 }");
        assert_eq!(reapplied.lost[0].after, Some(json!(5)));
        assert!(!settings.has_changes());
    }

    #[test]
    fn when_it_has_a_mistake_now_then_the_changes_stay_and_the_user_hears_about_it() {
        let place = Place::with("{ \"a\": 1 }");
        let settings = place.open();
        set(&settings, "a", json!(5));
        place.overwrite("{ \"a\": 1, ");

        let sentence = settings.reapply().unwrap_err();

        assert!(
            sentence.starts_with("Your changes can't be added"),
            "{sentence}"
        );
        assert!(settings.has_changes());
    }

    #[test]
    fn when_it_is_gone_then_that_is_known() {
        let place = Place::with("{}");
        let settings = place.open();
        fs::remove_file(&place.path).unwrap();
        assert_eq!(settings.compare_with_disk(), Ok(FileOnDisk::Missing));
    }
}

//! Reviewing and saving.

use super::*;
use crate::settings::comparison::LineKind;
use crate::settings::save::SaveOutcome;

/// The messages after saving. Fails the test if it didn't work.
fn save(settings: &Settings) -> Vec<String> {
    match settings.save().unwrap() {
        SaveOutcome::Saved { messages, .. } => messages,
        other => panic!("{other:?}"),
    }
}

/// Takes a setting at the top out of the file.
fn remove(settings: &Settings, name: &str) {
    let path = vec![PathStep::Name(name.to_owned())];
    settings.edit(SettingsEdit::Remove { path }).unwrap();
}

/// A file with a change that waits.
mod given_a_change {
    use super::*;

    #[test]
    fn when_it_is_saved_then_only_that_place_differs_and_the_old_version_is_kept() {
        let place = Place::with("{\r\n\t\"border_width\": 4, // mine\r\n\t\"b\": 2.50\r\n}\r\n");
        let settings = place.open();
        set(&settings, "border_width", json!(6));

        let SaveOutcome::Saved { file, messages, .. } = settings.save().unwrap() else {
            panic!("It was not saved.");
        };

        let expected = "{\r\n\t\"border_width\": 6, // mine\r\n\t\"b\": 2.50\r\n}\r\n";
        assert_eq!(place.text(), expected);
        assert_eq!(file.text, expected);
        assert!(matches!(
            file.content,
            Content::Editable { changes, can_undo: false, .. } if changes.is_empty()
        ));
        assert!(!settings.has_changes());
        assert_eq!(
            messages,
            ["Saved. komorebi reads the file again by itself."]
        );
        assert_eq!(place.neighbours(), Vec::<String>::new());
        let backups = Backups::new(&WindowsFiles, place.folder.path().join("backups"));
        let kept = backups.list(&place.path).unwrap();
        assert_eq!(kept.len(), 1);
        assert!(
            backups
                .read(&kept[0])
                .unwrap()
                .starts_with(b"{\r\n\t\"border_width\": 4")
        );
    }

    #[test]
    fn when_a_second_one_follows_then_it_is_saved_on_top() {
        let place = Place::with("{ \"border_width\": 4 }");
        let settings = place.open();
        set(&settings, "border_width", json!(6));
        save(&settings);
        set(&settings, "border_width", json!(8));
        save(&settings);
        assert_eq!(place.text(), "{ \"border_width\": 8 }");
    }

    #[test]
    fn when_it_is_reviewed_then_the_lines_and_the_old_values_that_stay_are_shown() {
        let place = Place::with("{\n\"a\": 1,\n\"b\": 2\n}");
        let settings = place.open();
        remove(&settings, "a");

        let review = settings.review().unwrap();

        assert_eq!(review.problems, []);
        assert_eq!(
            review.kept_until_restart,
            [[PathStep::Name("a".to_owned())]]
        );
        let removed: Vec<_> = review.lines[0]
            .iter()
            .filter(|line| line.kind == LineKind::Removed)
            .map(|line| line.text.as_str())
            .collect();
        assert_eq!(removed, ["\"a\": 1,"]);
        assert_eq!(place.text(), "{\n\"a\": 1,\n\"b\": 2\n}");
    }
}

/// What komorebi does afterwards depends on whether it runs, and on its file.
mod given_a_saved_change {
    use super::*;

    /// Saves a change, and returns what the user reads.
    fn message(used: Option<&str>, is_running: bool) -> String {
        save_in(&Place::with("{ \"a\": 1 }"), used, is_running)
    }

    /// The same for a place that goes on after it.
    fn save_in(place: &Place, used: Option<&str>, is_running: bool) -> String {
        let used = used.map(|name| place.folder.path().join(name));
        let settings = place.settings(used, is_running);
        settings.open(&place.path).unwrap();
        remove(&settings, "a");
        save(&settings).remove(0)
    }

    #[test]
    fn when_komorebi_uses_this_file_then_it_gets_both_versions_at_once() {
        let place = Place::with("{ \"a\": 1 }");
        let message = save_in(&place, Some("komorebi.json"), true);
        assert_eq!(place.applied(), [(json!({ "a": 1 }), json!({}))]);
        // It refused them, and the file is saved all the same
        assert!(message.starts_with("Saved."), "{message}");
    }

    #[test]
    fn when_komorebi_is_somewhere_else_or_does_not_run_then_it_gets_nothing() {
        for (used, is_running) in [("other.json", true), ("komorebi.json", false)] {
            let place = Place::with("{ \"a\": 1 }");
            save_in(&place, Some(used), is_running);
            assert_eq!(place.applied(), []);
        }
    }

    #[test]
    fn when_an_old_value_stays_until_a_restart_then_the_user_hears_about_it() {
        let message = message(Some("KOMOREBI.json"), true);
        assert!(message.contains("restart it"), "{message}");
    }

    #[test]
    fn when_komorebi_does_not_run_then_the_user_hears_when_it_counts() {
        let message = message(Some("komorebi.json"), false);
        assert!(message.contains("when it starts"), "{message}");
    }

    #[test]
    fn when_komorebi_uses_another_file_then_nothing_is_promised() {
        assert!(message(Some("other.json"), true).contains("another file"));
        assert!(message(None, true).contains("another file"));
    }
}

/// Values that komorebi doesn't accept.
mod given_a_problem {
    use super::*;

    #[test]
    fn when_it_came_with_a_change_then_nothing_is_saved_and_the_review_shows_it() {
        let place = Place::with("{ \"border_width\": 4 }");
        let settings = place.open();
        set(&settings, "border_width", json!(-1));

        assert_eq!(settings.save(), Ok(SaveOutcome::HasProblems));

        assert_eq!(place.text(), "{ \"border_width\": 4 }");
        assert!(settings.has_changes());
        let problems = settings.review().unwrap().problems;
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].place, "border_width");
        assert!(problems[0].is_new);
    }

    #[test]
    fn when_it_was_there_before_then_other_changes_can_be_saved() {
        let place = Place::with("{ \"border_width\": -1, \"b\": \"refuse me\" }");
        let settings = place.open();
        set(&settings, "c", json!(1));
        assert!(!settings.review().unwrap().problems[0].is_new);
        save(&settings);
        assert!(place.text().contains("\"c\": 1"));
    }

    #[test]
    fn when_only_komorebi_finds_it_then_nothing_is_saved_and_its_reason_is_told() {
        let place = Place::with("{}");
        let settings = place.open();
        set(&settings, "b", json!("refuse me"));

        let sentence = settings.save().unwrap_err();

        assert!(sentence.contains("Nothing was saved."), "{sentence}");
        assert!(sentence.contains("I said so"), "{sentence}");
        assert_eq!(place.text(), "{}");
        assert_eq!(place.neighbours(), Vec::<String>::new());
        assert!(settings.has_changes());
    }
}

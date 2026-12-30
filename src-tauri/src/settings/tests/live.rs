//! Changes that the program shows before they are saved.

use super::*;
use crate::preferences::Preferences;

/// The settings that the program was asked to show since the last time.
fn shown(place: &Place) -> Vec<Value> {
    place.shown.lock().unwrap().drain(..).collect()
}

/// A program that runs with the open file.
mod given_a_running_program {
    use super::*;

    #[test]
    fn when_nothing_is_changed_then_it_hears_nothing() {
        let place = Place::with("{ \"border_width\": 1 }");
        let settings = place.open();
        assert_eq!(settings.show_changes(), Ok(()));
        settings.stop_showing_changes();
        assert!(shown(&place).is_empty());
    }

    #[test]
    fn when_something_is_changed_then_it_is_shown_and_the_file_stays() {
        let place = Place::with("{ \"border_width\": 1 }");
        let settings = place.open();
        set(&settings, "border_width", json!(5));
        settings.show_changes().unwrap();
        assert_eq!(shown(&place), [json!({ "border_width": 5 })]);
        assert_eq!(place.text(), "{ \"border_width\": 1 }");
    }

    #[test]
    fn when_the_user_does_not_want_it_then_nothing_is_shown() {
        let place = Place::with("{ \"border_width\": 1 }");
        let store = place.preferences();
        let off = Preferences {
            shows_changes: false,
            ..Preferences::default()
        };
        store.change(off).unwrap();
        let settings = place.open();
        set(&settings, "border_width", json!(5));
        settings.show_changes().unwrap();
        assert!(shown(&place).is_empty());
    }

    #[test]
    fn when_it_refuses_a_change_then_the_user_reads_that_it_can_still_be_saved() {
        let settings = Place::with("{}").open();
        set(&settings, "border_width", json!(13));
        let message = settings.show_changes().unwrap_err();
        assert!(message.contains("You can still save them."), "{message}");
        assert!(settings.has_changes());
    }
}

/// A program that has nothing to do with the open file.
mod given_a_program_without_the_open_file {
    use super::*;

    /// What it was asked to show after a change.
    fn shown_with(used: Option<PathBuf>, is_running: bool) -> Vec<Value> {
        let place = Place::with("{}");
        let used = used.or_else(|| Some(place.path.clone()));
        let settings = place.settings(used, is_running);
        settings.open(&place.path).unwrap();
        set(&settings, "border_width", json!(5));
        settings.show_changes().unwrap();
        shown(&place)
    }

    #[test]
    fn when_it_does_not_run_or_uses_another_file_then_it_hears_nothing() {
        assert!(shown_with(None, false).is_empty());
        assert!(shown_with(Some("other.json".into()), true).is_empty());
        assert_eq!(shown_with(None, true).len(), 1);
    }
}

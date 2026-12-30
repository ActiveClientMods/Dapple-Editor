//! Which file is open, and changes to it that stay in the window.

use std::sync::Arc;

use komorebi::{Komorebi, Komorebic};
use programs::{CommandRunner, Finished, RunError};

use super::*;
use crate::settings::settings_file::SettingChange;

/// Finds no program to run.
struct NoPrograms;

impl CommandRunner for NoPrograms {
    fn run(
        &self,
        _: &std::ffi::OsStr,
        _: &[&std::ffi::OsStr],
        _: std::time::Duration,
    ) -> Result<Finished, RunError> {
        Err(RunError::NotFound)
    }
}

/// komorebi knows its file.
mod given_a_file {
    use super::*;

    #[test]
    fn when_it_is_found_then_it_is_open_and_unchanged() {
        let place = Place::with("{\r\n\t\"border\": true\r\n}");
        let settings = place.settings(Some(place.path.clone()), true);

        let file = settings.find().unwrap().unwrap();

        assert_eq!(file.text, "{\r\n\t\"border\": true\r\n}");
        assert!(matches!(file.content, Content::Editable { .. }));
        assert_eq!(settings.path(), Ok(place.path.clone()));
        assert_eq!(place.text(), "{\r\n\t\"border\": true\r\n}");
    }

    #[test]
    fn when_another_one_cannot_be_read_then_it_stays_open() {
        let place = Place::with("{}");
        let settings = place.open();

        let gone = place.folder.path().join("gone.json");
        let sentence = settings.open(&gone).unwrap_err();

        assert!(
            sentence.contains("gone.json\" can't be read."),
            "{sentence}"
        );
        assert_eq!(settings.path(), Ok(place.path.clone()));
    }
}

/// A file with settings, and changes to them.
mod given_an_open_file {
    use super::*;

    #[test]
    fn when_a_setting_changes_then_only_the_window_knows_about_it() {
        let place = Place::with("{ \"border_width\": 4 } // mine");
        let settings = place.open();
        assert!(!settings.has_changes());

        let file = set(&settings, "border_width", json!(6));

        assert_eq!(file.text, "{ \"border_width\": 6 } // mine");
        assert_eq!(
            file.content,
            Content::Editable {
                current: json!({ "border_width": 6 }),
                saved: json!({ "border_width": 4 }),
                changes: vec![SettingChange {
                    path: vec![PathStep::Name("border_width".to_owned())],
                    before: Some(json!(4)),
                    after: Some(json!(6)),
                }],
                can_undo: true,
                can_redo: false,
            }
        );
        assert!(settings.has_changes());
        assert_eq!(place.text(), "{ \"border_width\": 4 } // mine");
    }

    #[test]
    fn when_a_change_is_undone_then_it_can_be_brought_back() {
        let settings = Place::with("{}").open();
        let changed = set(&settings, "border_width", json!(6));

        assert_eq!(settings.undo().unwrap().text, "{}");
        assert!(!settings.has_changes());
        assert_eq!(settings.redo().unwrap(), changed);
    }

    #[test]
    fn when_it_has_a_mistake_then_nothing_can_be_changed_or_saved() {
        let settings = Place::with("{").open();
        let sentence = settings.edit(SettingsEdit::Remove { path: vec![] });
        assert!(sentence.unwrap_err().contains("Correct it first"));
        assert!(settings.save().unwrap_err().contains("Correct it first"));
        assert!(!settings.has_changes());
    }
}

/// komorebi has no file yet, or can't tell.
mod given_no_file {
    use super::*;

    #[test]
    fn when_it_is_looked_for_then_nothing_is_open() {
        let settings = Place::with("{}").settings(None, true);
        assert!(settings.find().unwrap().is_none());
        assert!(settings.path().unwrap_err().contains("Choose one"));
        assert!(settings.save().unwrap_err().contains("Choose one"));
        assert!(!settings.has_changes());
    }

    #[test]
    fn when_komorebi_is_missing_then_the_user_hears_about_it() {
        let komorebic = Komorebic::new("komorebic", Arc::new(NoPrograms));
        let program = Komorebi::new(komorebic, None);
        let files = Box::new(WindowsFiles);
        let preferences = Place::with("{}").preferences();
        let settings = Settings::new(Box::new(program), files, PathBuf::new(), preferences);
        assert!(settings.find().unwrap_err().contains("Install komorebi"));
    }
}

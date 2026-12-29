//! Tests how the connected monitors are read, with invented answers.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use std::ffi::OsStr;
use std::sync::Arc;
use std::time::Duration;

use komorebi::{Area, CommandRunner, Finished, Komorebi, Komorebic, Monitor, RunError};
use komorebi::{KomorebicError, SettingsProgram};

/// Answers every command in the same way.
struct Answer {
    /// Whether it ends well.
    is_success: bool,
    /// What it prints.
    output: &'static str,
}

impl CommandRunner for Answer {
    fn run(&self, _: &OsStr, arguments: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        assert_eq!(arguments, ["state"]);
        Ok(Finished {
            is_success: self.is_success,
            output: self.output.into(),
            errors: Vec::new(),
        })
    }
}

/// Asks a komorebi with this answer.
fn monitors(
    is_success: bool,
    output: &'static str,
) -> Result<Option<Vec<Monitor>>, KomorebicError> {
    let runner = Arc::new(Answer { is_success, output });
    Komorebi::new(Komorebic::new("komorebic", runner), None).monitors()
}

/// komorebi while it runs.
mod given_a_running_komorebi {
    use super::*;

    #[test]
    fn when_it_is_asked_then_the_monitors_have_their_place_and_what_settings_call_them() {
        let state = include_str!("../../../tests/fixtures/state.json");
        let monitors = monitors(true, state).unwrap().unwrap();
        assert_eq!(monitors.len(), 2);
        assert_eq!(monitors[0].ids, ["INV0001-1&invented&0", "SERIAL1"]);
        // In the answer, `right` is the width and `bottom` the height
        assert_eq!(
            monitors[1],
            Monitor {
                name: "INV0002".to_owned(),
                ids: vec!["INV0002-2&invented&0".to_owned()],
                area: Area {
                    left: -1920,
                    top: 180,
                    width: 1920,
                    height: 1080
                },
                work_area: Area {
                    left: -1920,
                    top: 180,
                    width: 1920,
                    height: 1032
                },
            }
        );
    }

    #[test]
    fn when_its_answer_has_another_form_then_the_error_shows_nothing_of_it() {
        let error = monitors(true, "{ \"windows\": \"secret title\" }").unwrap_err();
        assert!(matches!(error, KomorebicError::Unreadable { .. }));
        assert!(!error.to_string().contains("secret"));
    }
}

/// komorebi while it doesn't run.
mod given_no_running_komorebi {
    use super::*;

    #[test]
    fn when_it_is_asked_then_it_knows_no_monitors() {
        assert_eq!(monitors(false, "").unwrap(), None);
    }
}

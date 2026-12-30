//! Tests how the connected monitors and the version are read, with invented answers.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use std::ffi::OsStr;
use std::sync::Arc;
use std::time::Duration;

use komorebi::{Area, Komorebi, Komorebic, Monitor};
use komorebi::{KomorebicError, SettingsProgram};
use programs::{CommandRunner, Finished, RunError};

/// Answers every command in the same way.
struct Answer {
    /// Whether it ends well.
    is_success: bool,
    /// What it prints.
    output: &'static str,
}

impl CommandRunner for Answer {
    fn run(&self, _: &OsStr, _: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        Ok(Finished {
            is_success: self.is_success,
            output: self.output.into(),
            errors: Vec::new(),
        })
    }
}

/// A komorebi with this answer.
fn komorebi(is_success: bool, output: &'static str) -> Komorebi {
    let runner = Arc::new(Answer { is_success, output });
    Komorebi::new(Komorebic::new("komorebic", runner), None)
}

/// komorebi while it runs.
mod given_a_running_komorebi {
    use super::*;

    #[test]
    fn when_it_is_asked_then_the_monitors_have_their_place_and_what_settings_call_them() {
        let state = include_str!("../../../tests/fixtures/state.json");
        let monitors = komorebi(true, state).monitors().unwrap().unwrap();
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
        let error = komorebi(true, "{ \"windows\": \"secret title\" }")
            .monitors()
            .unwrap_err();
        assert!(matches!(error, KomorebicError::Unreadable { .. }));
        assert!(!error.to_string().contains("secret"));
    }
}

/// komorebi while it doesn't run.
mod given_no_running_komorebi {
    use super::*;

    #[test]
    fn when_it_is_asked_then_it_knows_no_monitors() {
        assert_eq!(komorebi(false, "").monitors().unwrap(), None);
    }
}

/// Installed versions of komorebi.
mod given_an_installed_version {
    use super::*;

    #[test]
    fn when_the_layouts_were_measured_with_it_then_there_is_nothing_to_say() {
        let komorebi = komorebi(true, "komorebic 0.1.41\r\ntag:invented\r\n");
        assert_eq!(komorebi.unmeasured_version().unwrap(), None);
    }

    #[test]
    fn when_it_is_another_one_then_its_number_is_known() {
        let komorebi = komorebi(true, "komorebic 0.2.0\n");
        assert_eq!(
            komorebi.unmeasured_version().unwrap(),
            Some("0.2.0".to_owned())
        );
    }

    #[test]
    fn when_the_answer_has_no_number_then_it_is_an_error() {
        let error = komorebi(true, "").unmeasured_version().unwrap_err();
        assert!(matches!(error, KomorebicError::Unreadable { .. }));
    }
}

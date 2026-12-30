//! Tests how a running komorebi shows changes that are not saved, and how it goes back.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use std::ffi::OsStr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use komorebi::{Komorebi, Komorebic, KomorebicError, Live, SettingsProgram};
use programs::{CommandRunner, Finished, RunError};
use serde_json::{Value, json};

/// An invented komorebi with two monitors. It remembers what it is told.
#[derive(Default)]
struct Recorder {
    /// The commands that change something.
    sent: Mutex<Vec<String>>,
    /// The questions.
    asked: Mutex<Vec<String>>,
    /// Which workspace the first monitor shows.
    workspace: Mutex<usize>,
    /// The command that it refuses.
    refused: Mutex<Option<&'static str>>,
}

impl Recorder {
    /// The answer to a question, or nothing for a command that changes something.
    fn answer(&self, name: &OsStr) -> Option<Vec<u8>> {
        Some(match name.to_str()? {
            "state" => {
                let state = include_str!("../../../tests/fixtures/state.json");
                let mut state: Value = serde_json::from_str(state).unwrap();
                let focused = &mut state["monitors"]["elements"][0]["workspaces"]["focused"];
                *focused = json!(*self.workspace.lock().unwrap());
                state.to_string().into_bytes()
            }
            "global-state" => include_bytes!("../../../tests/fixtures/global-state.json").to_vec(),
            "static-config-schema" => {
                include_bytes!("../../../tests/fixtures/schema.json").to_vec()
            }
            _ => return None,
        })
    }
}

impl CommandRunner for Recorder {
    fn run(&self, _: &OsStr, arguments: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        let line = arguments.join(OsStr::new(" ")).into_string().unwrap();
        let answer = self.answer(arguments[0]);
        let list = if answer.is_some() {
            &self.asked
        } else {
            &self.sent
        };
        list.lock().unwrap().push(line);
        let refused = *self.refused.lock().unwrap();
        Ok(Finished {
            is_success: refused.is_none_or(|name| arguments[0] != name),
            output: answer.unwrap_or_default(),
            errors: Vec::new(),
        })
    }
}

/// A komorebi that shows changes, and settings that are saved.
struct Session {
    /// The invented program.
    recorder: Arc<Recorder>,
    /// Talks to it.
    komorebi: Komorebi,
    /// What it shows only for now.
    live: Live,
    /// The settings in the file.
    saved: Value,
}

impl Session {
    /// Starts with the settings in the file.
    fn with(saved: Value) -> Self {
        let recorder = Arc::new(Recorder::default());
        let komorebic = Komorebic::new("komorebic", recorder.clone());
        Self {
            recorder,
            komorebi: Komorebi::new(komorebic, None),
            live: Live::default(),
            saved,
        }
    }

    /// Shows other settings, and returns the commands for them or why it failed.
    fn try_show(&mut self, wanted: &Value) -> Result<Vec<String>, KomorebicError> {
        self.recorder.sent.lock().unwrap().clear();
        self.komorebi
            .show_live(&self.saved, wanted, &mut self.live)?;
        Ok(self.recorder.sent.lock().unwrap().clone())
    }

    /// Shows other settings, and returns the commands for them.
    fn show(&mut self, wanted: &Value) -> Vec<String> {
        self.try_show(wanted).unwrap()
    }

    /// Goes back to the file, and returns the commands for that. Nothing may be left afterwards.
    fn go_back(&mut self) -> Vec<String> {
        let sent = self.show(&self.saved.clone());
        assert!(self.live.is_empty(), "{:?}", self.live);
        sent
    }
}

/// Settings that are in the file.
mod given_a_setting_in_the_file {
    use super::*;

    #[test]
    fn when_it_changes_twice_then_each_value_is_shown_and_the_first_one_comes_back() {
        let mut session = Session::with(json!({ "border_width": 6 }));
        assert_eq!(
            session.show(&json!({ "border_width": 7 })),
            ["border-width -- 7"]
        );
        assert_eq!(
            session.show(&json!({ "border_width": 8 })),
            ["border-width -- 8"]
        );
        assert_eq!(session.go_back(), ["border-width -- 6"]);
    }

    #[test]
    fn when_something_else_changes_then_it_is_not_sent_again() {
        let mut session = Session::with(json!({ "border_width": 6, "border": true }));
        session.show(&json!({ "border_width": 7, "border": true }));
        let sent = session.show(&json!({ "border_width": 7, "border": false }));
        assert_eq!(sent, ["border -- disable"]);
    }

    #[test]
    fn when_nothing_differs_then_komorebi_hears_nothing() {
        let mut session = Session::with(json!({ "border_width": 6, "monitors": [{}] }));
        assert!(session.go_back().is_empty());
        assert!(session.recorder.asked.lock().unwrap().is_empty());
    }

    #[test]
    fn when_it_is_taken_out_then_its_default_is_shown() {
        // 8 is the default in the invented schema
        let mut session = Session::with(json!({ "border_width": 6 }));
        assert_eq!(session.show(&json!({})), ["border-width -- 8"]);
        assert_eq!(session.go_back(), ["border-width -- 6"]);
    }
}

/// Settings that are not in the file, so that only komorebi knows their old value.
mod given_a_setting_that_the_file_does_not_have {
    use super::*;

    #[test]
    fn when_it_is_new_then_komorebi_tells_what_comes_back() {
        let mut session = Session::with(json!({}));
        let wanted = json!({
            "border_width": 9,
            "stackbar": { "mode": "Always" },
            "border_colours": { "monocle": "#ff0000" },
        });
        assert_eq!(
            session.show(&wanted),
            [
                "border-width -- 9",
                "stackbar-mode -- always",
                "border-colour -w monocle -- 255 0 0",
            ]
        );
        assert_eq!(
            session.go_back(),
            [
                "border-width -- 4",
                "stackbar-mode -- on-stack",
                "border-colour -w monocle -- 10 20 30",
            ]
        );
    }

    #[test]
    fn when_nobody_knows_the_old_value_then_it_waits_until_it_is_saved() {
        let mut session = Session::with(json!({ "monitors": [{ "workspaces": [{}] }] }));
        let wanted = json!({
            "border_colours": { "stack": "#ff0000" },
            "monitors": [{ "workspaces": [{ "name": "new", "layout": "Rows" }] }],
        });
        assert!(session.show(&wanted).is_empty());
        assert!(session.live.is_empty());
    }

    #[test]
    fn when_it_is_an_offset_then_it_goes_back_to_none() {
        let mut session = Session::with(json!({}));
        let offset = json!({ "left": 5, "top": 0, "right": 5, "bottom": 0 });
        session.show(&json!({ "global_work_area_offset": offset }));
        assert_eq!(session.go_back(), ["global-work-area-offset -- 0 0 0 0"]);
    }
}

/// Settings of a workspace.
mod given_a_workspace {
    use super::*;

    /// Settings with two workspaces on the first monitor.
    fn with(first: &str, second: &str) -> Value {
        json!({ "monitors": [{ "workspaces": [{ "layout": first }, { "layout": second }] }] })
    }

    #[test]
    fn when_somebody_goes_to_another_one_then_the_first_one_stays_changed_and_comes_back() {
        let mut session = Session::with(with("BSP", "BSP"));
        let sent = session.show(&with("Rows", "BSP"));
        assert_eq!(sent, ["workspace-layout -- 0 0 rows"]);

        *session.recorder.workspace.lock().unwrap() = 1;
        let sent = session.show(&with("Rows", "Grid"));
        assert_eq!(sent, ["workspace-layout -- 0 1 grid"]);

        assert_eq!(
            session.go_back(),
            ["workspace-layout -- 0 1 bsp", "workspace-layout -- 0 0 bsp"]
        );
    }

    #[test]
    fn when_its_layout_is_no_longer_the_only_one_then_the_old_one_comes_back() {
        let mut session = Session::with(with("BSP", "BSP"));
        session.show(&with("Rows", "BSP"));
        let mut wanted = with("Rows", "BSP");
        wanted["monitors"][0]["workspaces"][0]["layout_rules"] = json!({ "2": "Grid" });
        assert_eq!(session.show(&wanted), ["workspace-layout -- 0 0 bsp"]);
        assert!(session.live.is_empty());
    }
}

/// A file that somebody else changed while komorebi shows changes.
mod given_a_newer_file {
    use super::*;

    #[test]
    fn when_it_is_shown_then_its_values_come_back_and_not_the_old_ones() {
        let mut session = Session::with(json!({ "border_width": 6 }));
        session.show(&json!({ "border_width": 12 }));
        session.saved = json!({ "border_width": 3 });
        assert_eq!(session.go_back(), ["border-width -- 3"]);
    }
}

/// Changes that komorebi shows already when they are saved.
mod given_saved_changes {
    use super::*;

    #[test]
    fn when_they_are_in_the_file_then_nothing_goes_back() {
        let mut session = Session::with(json!({ "border_width": 6 }));
        session.show(&json!({ "border_width": 12 }));
        session.saved = json!({ "border_width": 12 });
        assert!(session.go_back().is_empty());
    }
}

/// A command that komorebi refuses.
mod given_a_refusal {
    use super::*;

    #[test]
    fn when_it_happens_then_what_was_shown_before_still_goes_back() {
        let mut session = Session::with(json!({ "border": true, "border_width": 6 }));
        *session.recorder.refused.lock().unwrap() = Some("border-width");
        let wanted = json!({ "border": false, "border_width": 7 });
        let error = session.try_show(&wanted).unwrap_err();
        assert!(error.to_string().contains("border-width"), "{error}");

        *session.recorder.refused.lock().unwrap() = None;
        assert_eq!(session.go_back(), ["border -- enable"]);
    }
}

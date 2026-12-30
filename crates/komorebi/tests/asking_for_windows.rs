//! Tests how the open windows are read, with invented answers.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use std::ffi::OsStr;
use std::sync::Arc;
use std::time::Duration;

use komorebi::{Komorebi, Komorebic, SettingsProgram};
use programs::{CommandRunner, Finished, RunError};

/// Answers every command with this text, or ends badly without one.
struct Answer(Option<&'static str>);

impl CommandRunner for Answer {
    fn run(&self, _: &OsStr, _: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        Ok(Finished {
            is_success: self.0.is_some(),
            output: self.0.unwrap_or_default().into(),
            errors: Vec::new(),
        })
    }
}

/// The titles, programs and classes that komorebi names with this answer.
fn windows(answer: Option<&'static str>) -> Option<Vec<[String; 3]>> {
    let komorebic = Komorebic::new("komorebic", Arc::new(Answer(answer)));
    let windows = Komorebi::new(komorebic, None).windows().unwrap()?;
    let texts = windows
        .into_iter()
        .map(|window| [window.title, window.exe, window.class]);
    Some(texts.collect())
}

/// komorebi while it runs.
mod given_a_running_komorebi {
    use super::*;

    #[test]
    fn when_windows_are_tiled_floating_and_named_twice_then_each_is_there_once() {
        let state = r#"{ "monitors": { "elements": [{ "workspaces": { "elements": [{
            "containers": { "elements": [{ "windows": { "elements": [
                { "hwnd": 1, "title": "A", "exe": "a.exe", "class": "Main" },
                { "hwnd": 2, "title": "", "exe": "a.exe", "class": "Main" },
                { "hwnd": 3, "title": "A", "exe": "a.exe", "class": "Main" }
            ] } }] },
            "floating_windows": { "elements": [{ "title": "B", "exe": "b.exe", "class": "Dialog" }] },
            "maximized_window": null
        }] } }] } }"#;
        let expected = [
            ["A", "a.exe", "Main"],
            ["", "a.exe", "Main"],
            ["B", "b.exe", "Dialog"],
        ];
        assert_eq!(windows(Some(state)).unwrap(), expected);
    }
}

/// komorebi while it doesn't run.
mod given_no_running_komorebi {
    use super::*;

    #[test]
    fn when_it_is_asked_then_it_knows_no_windows() {
        assert_eq!(windows(None), None);
    }
}

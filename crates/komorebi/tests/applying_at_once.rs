//! Tests which commands bring new settings to a running komorebi before it reads the file.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use std::ffi::OsStr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use komorebi::{Komorebi, Komorebic, SettingsProgram};
use programs::{CommandRunner, Finished, RunError};
use serde_json::{Value, json};

/// Remembers every command that changes something, and answers with two monitors.
#[derive(Default)]
struct Recorder {
    /// The commands.
    sent: Mutex<Vec<String>>,
    /// The command that it refuses.
    refused: Option<&'static str>,
}

impl CommandRunner for Recorder {
    fn run(&self, _: &OsStr, arguments: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        let is_question = arguments[0] == "state";
        if !is_question {
            let line = arguments.join(OsStr::new(" "));
            self.sent.lock().unwrap().push(line.into_string().unwrap());
        }
        Ok(Finished {
            is_success: self.refused.is_none_or(|name| arguments[0] != name),
            output: include_bytes!("../../../tests/fixtures/state.json").to_vec(),
            errors: Vec::new(),
        })
    }
}

/// The commands between two versions of the settings.
fn sent(before: &Value, after: &Value) -> Vec<String> {
    let recorder = Arc::new(Recorder::default());
    let komorebic = Komorebic::new("komorebic", recorder.clone());
    Komorebi::new(komorebic, None)
        .apply_at_once(before, after)
        .unwrap();
    recorder.sent.lock().unwrap().clone()
}

/// Settings at the top of the file.
mod given_settings_for_all_windows {
    use super::*;

    #[test]
    fn when_nothing_differs_then_nothing_is_sent() {
        let settings = json!({ "border": true, "border_width": 4, "monitors": [{}] });
        assert!(sent(&settings, &settings).is_empty());
    }

    #[test]
    fn when_one_differs_then_only_its_command_is_sent() {
        let before = json!({ "border": true, "border_width": 4 });
        let after = json!({ "border": true, "border_width": 7 });
        assert_eq!(sent(&before, &after), ["border-width -- 7"]);
    }

    #[test]
    fn when_they_are_new_then_each_value_is_written_as_the_command_wants_it() {
        let after = json!({
            "border": false,
            "border_offset": -1,
            "border_style": "Rounded",
            "border_implementation": "Windows",
            "stackbar": { "mode": "OnStack", "height": 40 },
            "transparency": true,
            "transparency_alpha": 210,
            "global_work_area_offset": { "left": 1, "top": 2, "right": 3, "bottom": 4 },
        });
        assert_eq!(
            sent(&json!({}), &after),
            [
                "border -- disable",
                "border-offset -- -1",
                "border-style -- rounded",
                "border-implementation -- windows",
                "stackbar-mode -- on-stack",
                "transparency -- enable",
                "transparency-alpha -- 210",
                "global-work-area-offset -- 1 2 3 4",
            ]
        );
    }

    #[test]
    fn when_one_is_gone_or_unknown_then_the_file_has_to_do_it() {
        let before = json!({ "border_width": 4, "resize_delta": 1 });
        let after = json!({ "resize_delta": 2, "border": null });
        assert!(sent(&before, &after).is_empty());
    }
}

/// Colours of borders.
mod given_colours {
    use super::*;

    #[test]
    fn when_they_differ_then_both_forms_are_understood() {
        let before = json!({ "border_colours": { "single": "#5c8a64", "stack": "#000000" } });
        let after = json!({ "border_colours": {
            "single": "#FF8000",
            "stack": "#000000",
            "unfocused_locked": { "r": 1, "g": 2, "b": 3 },
        } });
        assert_eq!(
            sent(&before, &after),
            [
                "border-colour -w single -- 255 128 0",
                "border-colour -w unfocused-locked -- 1 2 3",
            ]
        );
    }

    #[test]
    fn when_one_can_not_be_read_then_it_is_left_out() {
        let after =
            json!({ "border_colours": { "single": "#fff", "stack": "ä1234", "monocle": 5 } });
        assert!(sent(&json!({}), &after).is_empty());
    }

    #[test]
    fn when_there_is_a_theme_then_its_colours_stay() {
        let after = json!({ "theme": { "name": "x" }, "border_colours": { "single": "#ffffff" } });
        assert!(sent(&json!({}), &after).is_empty());
    }
}

/// Settings of monitors and workspaces. The invented komorebi has two monitors, and each shows its first
/// workspace.
mod given_a_workspace {
    use super::*;

    /// Settings with this workspace, and one that can't be seen.
    fn with(workspace: &Value) -> Value {
        json!({ "monitors": [{ "workspaces": [workspace, { "name": "hidden" }] }] })
    }

    #[test]
    fn when_it_changes_then_its_commands_name_the_monitor_and_the_workspace() {
        let before = with(&json!({ "name": "a", "layout": "BSP" }));
        let after = with(&json!({
            "name": "my work",
            "layout": "UltrawideVerticalStack",
            "workspace_padding": 0,
            "container_padding": 5,
            "work_area_offset": { "left": 0, "top": -5, "right": 0, "bottom": 0 },
        }));
        assert_eq!(
            sent(&before, &after),
            [
                "workspace-layout -- 0 0 ultrawide-vertical-stack",
                "workspace-name -- 0 0 my work",
                "workspace-work-area-offset -- 0 0 0 -5 0 0",
                "workspace-padding -- 0 0 0",
                "container-padding -- 0 0 5",
            ]
        );
    }

    #[test]
    fn when_nobody_sees_it_then_the_file_has_to_do_it() {
        let before = json!({ "monitors": [{ "workspaces": [{}, { "layout": "BSP" }] }] });
        let after = json!({ "monitors": [{ "workspaces": [{}, { "layout": "Rows" }] }] });
        assert!(sent(&before, &after).is_empty());
    }

    #[test]
    fn when_a_padding_for_all_changes_then_only_workspaces_without_an_own_one_get_it() {
        let with = |padding: u8| {
            json!({ "default_workspace_padding": padding, "default_container_padding": 1, "monitors": [
                { "workspaces": [{ "container_padding": 3 }] },
                { "workspace_padding": 8, "workspaces": [{}] },
            ] })
        };
        assert_eq!(sent(&with(10), &with(20)), ["workspace-padding -- 0 0 20"]);
    }

    #[test]
    fn when_its_own_padding_is_gone_then_it_gets_the_one_of_its_monitor() {
        let with = |workspace: Value| {
            json!({ "default_workspace_padding": 10, "monitors": [
                { "workspace_padding": 8, "workspaces": [workspace] },
            ] })
        };
        let before = with(json!({ "workspace_padding": 3 }));
        assert_eq!(
            sent(&before, &with(json!({}))),
            ["workspace-padding -- 0 0 8"]
        );
    }

    #[test]
    fn when_something_else_decides_about_the_layout_too_then_the_file_has_to_do_it() {
        for name in [
            "layout_rules",
            "custom_layout",
            "custom_layout_rules",
            "tile",
        ] {
            let before = with(&json!({ "layout": "BSP", name: false }));
            let after = with(&json!({ "layout": "Rows", name: false }));
            assert!(sent(&before, &after).is_empty(), "{name}");
        }
    }

    #[test]
    fn when_its_monitor_is_not_connected_then_nothing_is_sent() {
        let offset = json!({ "left": 0, "top": 5, "right": 0, "bottom": 5 });
        let after = json!({ "monitors": [{}, { "work_area_offset": offset }, { "work_area_offset": offset }] });
        assert_eq!(
            sent(&json!({}), &after),
            ["monitor-work-area-offset -- 1 0 5 0 5"]
        );
    }

    #[test]
    fn when_the_file_names_its_monitors_then_only_those_at_their_place_get_commands() {
        let monitors = json!([
            { "workspaces": [{ "layout": "Rows" }] },
            { "workspaces": [{ "layout": "Grid" }] },
        ]);
        let named =
            |names: Value| json!({ "display_index_preferences": names, "monitors": monitors });
        let first = "workspace-layout -- 0 0 rows";
        let second = "workspace-layout -- 1 0 grid";
        let both = named(json!({ "0": "SERIAL1", "1": "INV0002-2&invented&0" }));
        assert_eq!(sent(&json!({}), &both), [first, second]);
        // The second one isn't named, so another monitor could take its place
        assert_eq!(sent(&json!({}), &named(json!({ "0": "SERIAL1" }))), [first]);
        let swapped = named(json!({ "0": "INV0002-2&invented&0", "1": "SERIAL1" }));
        assert!(sent(&json!({}), &swapped).is_empty());
    }
}

/// A command that komorebi refuses.
mod given_a_refusal {
    use super::*;

    #[test]
    fn when_it_happens_then_the_error_names_the_command_but_no_value() {
        let recorder = Recorder {
            refused: Some("workspace-name"),
            ..Recorder::default()
        };
        let komorebi = Komorebi::new(Komorebic::new("komorebic", Arc::new(recorder)), None);
        let after = json!({ "monitors": [{ "workspaces": [{ "name": "secret" }] }] });
        let error = komorebi.apply_at_once(&json!({}), &after).unwrap_err();
        assert!(error.to_string().contains("workspace-name"), "{error}");
        assert!(!error.to_string().contains("secret"), "{error}");
    }
}

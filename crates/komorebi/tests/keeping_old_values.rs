//! Tests which changes only count after a restart of komorebi. Each one was measured.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use std::ffi::OsStr;
use std::sync::Arc;
use std::time::Duration;

use document::{Document, Draft, Edit};
use komorebi::{Komorebi, Komorebic, SettingsProgram};
use programs::{CommandRunner, Finished, RunError};
use serde_json::{Value, json};

/// Is never asked.
struct NoCommands;

impl CommandRunner for NoCommands {
    fn run(&self, _: &OsStr, _: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        Err(RunError::NotFound)
    }
}

/// The places of the changes between two versions that need a restart.
fn kept(before: &Value, after: &Value) -> Vec<String> {
    let komorebi = Komorebi::new(Komorebic::new("komorebic", Arc::new(NoCommands)), None);
    let mut draft = Draft::new(Document::from_bytes(before.to_string().as_bytes()).unwrap());
    draft
        .apply(Edit::Set {
            path: document::ValuePath::default(),
            value: after.clone(),
        })
        .unwrap();
    draft
        .changes()
        .iter()
        .filter(|change| komorebi.keeps_until_restart(change))
        .map(|change| change.path.to_string())
        .collect()
}

/// Settings that are taken out of the file.
mod given_a_removed_setting {
    use super::*;

    #[test]
    fn when_komorebi_goes_back_to_the_default_then_it_is_not_kept() {
        let before = json!({ "border_style": "Square", "resize_delta": 7 });
        assert!(kept(&before, &json!({})).is_empty());
    }

    #[test]
    fn when_komorebi_does_not_go_back_then_it_is_kept() {
        let before = json!({ "border_width": 5, "stackbar": { "mode": "Always", "height": 3 } });
        assert_eq!(kept(&before, &json!({})), ["border_width", "stackbar"]);
        let after = json!({ "border_width": 5, "stackbar": { "mode": "Always" } });
        assert_eq!(kept(&before, &after), ["stackbar.height"]);
    }

    #[test]
    fn when_it_belongs_to_a_monitor_or_a_workspace_then_the_same_name_can_differ() {
        let offset = json!({ "left": 1, "top": 1, "right": 1, "bottom": 1 });
        let before = json!({
            "global_work_area_offset": offset,
            "monitors": [{
                "work_area_offset": offset,
                "workspaces": [{ "layout": "Grid", "work_area_offset": offset }]
            }]
        });
        let after = json!({ "monitors": [{ "workspaces": [{}] }] });
        assert_eq!(
            kept(&before, &after),
            [
                "monitors[0].work_area_offset",
                "monitors[0].workspaces[0].layout"
            ]
        );
    }
}

/// Settings with another value.
mod given_another_value {
    use super::*;

    #[test]
    fn when_the_file_has_it_then_komorebi_uses_it_at_once() {
        let before = json!({ "border_width": 5, "border_colours": { "single": "#ffffff" } });
        let after = json!({ "border_width": 6, "border_colours": { "single": "#000000" } });
        assert!(kept(&before, &after).is_empty());
    }
}

/// Animations, with values for everything or for each kind.
mod given_animations {
    use super::*;

    #[test]
    fn when_they_or_a_part_are_removed_then_they_are_kept() {
        let before = json!({ "animation": { "enabled": true, "duration": 900 } });
        assert_eq!(kept(&before, &json!({})), ["animation"]);
        let after = json!({ "animation": { "enabled": true } });
        assert_eq!(kept(&before, &after), ["animation.duration"]);
    }

    #[test]
    fn when_one_value_for_all_is_split_then_it_is_kept_for_what_is_left_out() {
        let before = json!({ "animation": { "enabled": true, "duration": 900 } });
        let after = |enabled: Value, duration: Value| json!({ "animation": { "enabled": enabled, "duration": duration } });
        assert_eq!(
            kept(
                &before,
                &after(
                    json!({ "transparency": true }),
                    json!({ "transparency": 9 })
                )
            ),
            ["animation.enabled", "animation.duration"]
        );
        let both = json!({ "movement": 1, "transparency": 2 });
        assert_eq!(
            kept(
                &before,
                &after(json!({ "movement": true, "transparency": true }), both)
            ),
            [""; 0]
        );
    }

    #[test]
    fn when_all_are_on_and_one_kind_is_turned_off_then_it_is_kept() {
        let before = json!({ "animation": { "enabled": true } });
        let after =
            json!({ "animation": { "enabled": { "movement": false, "transparency": true } } });
        assert_eq!(kept(&before, &after), ["animation.enabled"]);
        assert!(kept(&after, &before).is_empty());
        assert!(kept(&json!({ "animation": { "enabled": false } }), &after).is_empty());
    }
}

/// Lists of rules.
mod given_rules {
    use super::*;

    #[test]
    fn when_one_is_added_then_it_counts_at_once() {
        let before = json!({ "ignore_rules": [{ "id": "a" }] });
        let after = json!({ "ignore_rules": [{ "id": "b" }, { "id": "a" }] });
        assert!(kept(&before, &after).is_empty());
        assert!(kept(&json!({}), &after).is_empty());
    }

    #[test]
    fn when_one_is_removed_or_changed_then_the_old_one_is_kept() {
        let before = json!({ "ignore_rules": [{ "id": "a" }, { "id": "b" }] });
        let removed = json!({ "ignore_rules": [{ "id": "b" }] });
        assert_eq!(kept(&before, &removed), ["ignore_rules"]);
        let changed = json!({ "ignore_rules": [{ "id": "a" }, { "id": "c" }] });
        assert_eq!(kept(&before, &changed), ["ignore_rules[1].id"]);
        assert_eq!(kept(&before, &json!({})), ["ignore_rules"]);
    }
}

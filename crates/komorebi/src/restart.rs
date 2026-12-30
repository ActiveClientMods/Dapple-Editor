//! Knows which old values komorebi goes on using until it is restarted.
//!
//! komorebi reads the file again when it changes, and uses every value that it finds there. But some
//! settings don't go back to their default when they are gone, and a list of rules only ever grows.
//! This was measured with komorebi 0.1.41, see `docs/schema.md`.

use document::{Change, Step};
use serde_json::Value;

/// Settings that keep their value when they, or a part of them, are taken out of the file.
const KEPT: [&str; 11] = [
    "animation",
    "border",
    "border_colours",
    "border_offset",
    "border_width",
    "display_index_preferences",
    "monitor_index_preferences",
    "stackbar",
    "transparency",
    "transparency_alpha",
    "window_hiding_behaviour",
];

/// Lists of rules. A rule that was used once counts until a restart.
const RULES: [&str; 6] = [
    "ignore_rules",
    "layered_applications",
    "manage_rules",
    "object_name_change_applications",
    "transparency_ignore_rules",
    "tray_and_multi_window_applications",
];

/// The same as [`KEPT`] for a monitor.
const KEPT_OF_MONITOR: [&str; 1] = ["work_area_offset"];

/// The same as [`KEPT`] for a workspace.
const KEPT_OF_WORKSPACE: [&str; 2] = ["layout", "work_area_offset_rules"];

/// The kinds of animations. Each can have values of its own.
const ANIMATED: [&str; 2] = ["movement", "transparency"];

/// Whether komorebi goes on using the old value after this change.
pub fn is_kept(change: &Change) -> bool {
    let is_gone = matches!(change.after, None | Some(Value::Null));
    match change.path.steps() {
        [Step::Name(name), inside @ ..] if RULES.contains(&name.as_str()) => {
            !inside.is_empty() || loses_rule(change)
        }
        [Step::Name(name), Step::Name(_)] if name == "animation" => is_gone || is_split(change),
        [Step::Name(name), ..] if KEPT.contains(&name.as_str()) => is_gone,
        [Step::Name(_), Step::Index(_), Step::Name(name)] => {
            is_gone && KEPT_OF_MONITOR.contains(&name.as_str())
        }
        [
            Step::Name(_),
            Step::Index(_),
            Step::Name(_),
            Step::Index(_),
            Step::Name(name),
        ] => is_gone && KEPT_OF_WORKSPACE.contains(&name.as_str()),
        _ => false,
    }
}

/// Whether one value for all animations was replaced by values that leave out a kind. The old one still
/// counts for this kind. An animation that is on for all can't be turned off for one kind either.
fn is_split(change: &Change) -> bool {
    let (Some(before), Some(Value::Object(after))) = (&change.before, &change.after) else {
        return false;
    };
    ANIMATED.iter().any(|kind| match before {
        Value::Null | Value::Object(_) | Value::Bool(false) => false,
        Value::Bool(true) => after.get(*kind) != Some(&Value::Bool(true)),
        _ => !after.contains_key(*kind),
    })
}

/// Whether one of the old rules isn't in the new list.
fn loses_rule(change: &Change) -> bool {
    let rules = |value: &Option<Value>| match value {
        Some(Value::Array(rules)) => rules.clone(),
        _ => Vec::new(),
    };
    let after = rules(&change.after);
    rules(&change.before)
        .iter()
        .any(|rule| !after.contains(rule))
}

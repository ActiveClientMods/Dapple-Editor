//! Tests what is said about values that a program accepts.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use schema::{Kind, find_hints, read};
use serde_json::{Value, json};

/// All hints about a value, as `place: sentence`.
fn hints(part: &Value, value: &Value) -> Vec<String> {
    let schema = json!({ "properties": { "a": part } });
    let kind = Kind::Group {
        settings: read(&schema),
        refuses_others: false,
    };
    find_hints(&kind, &json!({ "a": value }))
        .iter()
        .map(|hint| format!("{}: {}", hint.path, hint.message))
        .collect()
}

/// What is said about a name that nobody knows.
const NO_EFFECT: &str = "Nothing here has this name, so it has no effect. Is it misspelled?";

/// Names that the schema doesn't have.
mod given_an_unknown_name {
    use super::*;

    #[test]
    fn when_it_is_inside_of_lists_and_maps_then_its_place_is_named() {
        let group = json!({ "type": "object", "properties": { "x": { "type": "string" } } });
        let list = json!({ "type": "array", "items": group });
        let map = json!({ "type": "object", "additionalProperties": group });
        assert_eq!(
            hints(&list, &json!([{ "x": "" }, { "y": 1 }])),
            [format!("a[1].y: {NO_EFFECT}")]
        );
        assert_eq!(
            hints(&map, &json!({ "one": { "y": 1 } })),
            [format!("a.one.y: {NO_EFFECT}")]
        );
    }

    #[test]
    fn when_the_program_refuses_it_then_that_is_no_hint() {
        let group = json!({ "type": "object", "additionalProperties": false, "properties": {} });
        assert_eq!(hints(&group, &json!({ "y": 1 })), [""; 0]);
    }

    #[test]
    fn when_one_of_the_variants_has_it_then_nothing_is_said() {
        let either = json!({ "anyOf": [
            { "type": "object", "properties": { "x": { "type": "string" } } },
            { "type": "object", "properties": { "y": { "type": "string" } } },
        ] });
        assert_eq!(hints(&either, &json!({ "y": "" })), [""; 0]);
        assert_eq!(
            hints(&either, &json!({ "y": "", "z": 1 })),
            [format!("a.z: {NO_EFFECT}")]
        );
    }
}

/// Parts that the schema calls outdated.
mod given_something_outdated {
    use super::*;

    #[test]
    fn when_a_setting_is_used_then_it_is_said() {
        let group = json!({ "type": "object", "properties": {
            "old": { "type": "string", "deprecated": true }, "new": { "type": "string" } } });
        assert_eq!(
            hints(&group, &json!({ "old": "", "new": "" })),
            ["a.old: This setting is outdated."]
        );
    }

    #[test]
    fn when_a_value_is_used_then_it_is_said() {
        let choice = json!({ "oneOf": [
            { "const": "New" }, { "const": "Old", "deprecated": true } ] });
        assert_eq!(hints(&choice, &json!("New")), [""; 0]);
        assert_eq!(
            hints(&choice, &json!("Old")),
            ["a: This value is outdated."]
        );
    }
}

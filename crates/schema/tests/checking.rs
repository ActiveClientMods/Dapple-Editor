//! Tests which values are refused, and with which words.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use schema::{Kind, check, read};
use serde_json::{Value, json};

/// Everything that is wrong with `value`, as `place: sentence`.
fn problems(part: &Value, value: &Value) -> Vec<String> {
    let schema = json!({ "properties": { "a": part } });
    let kind = Kind::Group {
        settings: read(&schema),
        refuses_others: false,
    };
    check(&kind, &json!({ "a": value }))
        .iter()
        .map(|problem| format!("{}: {}", problem.path, problem.message))
        .collect()
}

/// Two kinds of a theme. Each has a fixed name and a setting that only it has.
fn theme() -> Value {
    json!({ "oneOf": [
        { "type": "object", "required": ["palette", "name"], "properties": {
            "palette": { "const": "One" }, "name": { "type": "string" } } },
        { "type": "object", "required": ["palette", "colour"], "properties": {
            "palette": { "const": "Own" }, "colour": { "type": "string", "format": "color-hex" } } },
    ] })
}

/// Values that fit.
mod given_a_value_that_fits {
    use super::*;

    #[test]
    fn when_it_is_checked_then_there_is_no_problem() {
        let hex = json!({ "type": "string", "format": "color-hex" });
        for (part, value) in [
            (json!({ "type": "boolean" }), json!(false)),
            (json!({ "type": ["boolean", "null"] }), json!(null)),
            (json!({ "type": "integer", "format": "uint8" }), json!(255)),
            (json!({ "type": "number" }), json!(3)),
            (hex.clone(), json!("#abc")),
            (hex.clone(), json!("#ABCDEF12")),
            (hex, json!({ "r": 1, "g": 2, "b": 3 })),
            (
                theme(),
                json!({ "palette": "Own", "colour": "#123456", "nobody_knows": 1 }),
            ),
            (json!({}), json!([1, { "x": null }])),
        ] {
            assert_eq!(problems(&part, &value), [""; 0], "{part} {value}");
        }
    }
}

/// Values that komorebi would refuse.
mod given_a_wrong_value {
    use super::*;

    #[test]
    fn when_it_is_checked_then_the_sentence_says_what_it_has_to_be() {
        for (part, value, expected) in [
            (json!({ "type": "boolean" }), json!("yes"), "true or false"),
            (json!({ "type": "boolean" }), json!(null), "true or false"),
            (
                json!({ "type": "integer", "format": "uint8" }),
                json!(256),
                "a whole number from 0 to 255",
            ),
            (
                json!({ "type": "integer", "format": "uint8" }),
                json!(4.0),
                "a whole number from 0 to 255",
            ),
            (
                json!({ "type": "number", "minimum": 0.1 }),
                json!(0),
                "a number from 0.1 on",
            ),
            (
                json!({ "type": "string", "format": "color-hex" }),
                json!("red"),
                "a colour such as #5c8a64",
            ),
            (
                json!({ "enum": ["Up", "Down"] }),
                json!("up"),
                "one of Up, Down",
            ),
            (
                json!({ "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 }),
                json!([1]),
                "a list of 4 values",
            ),
            (
                json!({ "oneOf": [{ "type": "boolean" }, { "type": "string" }] }),
                json!(1),
                "true or false, or a text",
            ),
        ] {
            assert_eq!(
                problems(&part, &value),
                [format!("a: It has to be {expected}.")]
            );
        }
    }

    #[test]
    fn when_it_is_deep_inside_then_the_problem_names_the_place() {
        let part = json!({ "type": "array", "items": { "type": "object",
            "additionalProperties": { "type": "boolean" } } });
        assert_eq!(
            problems(&part, &json!([{}, { "x": true, "y": 0 }])),
            ["a[1].y: It has to be true or false."]
        );
    }

    #[test]
    fn when_a_needed_setting_is_missing_then_the_problem_names_it() {
        let part = json!({ "type": "object", "required": ["name"], "properties": {
            "name": { "type": "string" } } });
        assert_eq!(
            problems(&part, &json!({})),
            ["a: The setting name is missing."]
        );
    }

    #[test]
    fn when_a_group_refuses_other_names_then_one_is_a_problem() {
        let part = json!({ "type": "object", "additionalProperties": false,
            "properties": { "x": { "type": "string" } } });
        assert_eq!(
            problems(&part, &json!({ "x": "", "y": 1 })),
            ["a: The setting y isn't known here."]
        );
    }

    #[test]
    fn when_a_name_has_to_be_a_number_then_another_name_is_a_problem() {
        let part =
            json!({ "type": "object", "patternProperties": { "^\\d+$": { "type": "string" } } });
        assert_eq!(
            problems(&part, &json!({ "3": "x", "three": "x" })),
            ["a: The name \"three\" has to be a whole number."]
        );
    }

    #[test]
    fn when_no_variant_fits_then_only_the_one_that_was_meant_is_explained() {
        assert_eq!(
            problems(&theme(), &json!({ "palette": "Own", "colour": "red" })),
            ["a.colour: It has to be a colour such as #5c8a64."]
        );
        assert_eq!(
            problems(&theme(), &json!({ "palette": "Own" })),
            ["a: The setting colour is missing."]
        );
    }
}

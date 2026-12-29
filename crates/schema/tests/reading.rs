//! Tests how a schema becomes descriptions of settings.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::panic)]

use schema::{Kind, Setting, read};
use serde_json::{Value, json};

/// Reads a schema with one setting `a` and these definitions.
fn setting(part: &Value, definitions: &Value) -> Setting {
    let schema = json!({ "type": "object", "properties": { "a": part }, "$defs": definitions });
    let mut settings = read(&schema);
    assert_eq!(settings.len(), 1);
    settings.remove(0)
}

/// Reads what a setting without definitions can be.
fn kind(part: &Value) -> Kind {
    setting(part, &json!({})).kind
}

/// The values of a choice.
fn values(kind: &Kind) -> Vec<&Value> {
    match kind {
        Kind::Choice { choices } => choices.iter().map(|choice| &choice.value).collect(),
        other => panic!("{other:?} is no choice"),
    }
}

/// Settings as a program generates them.
mod given_a_setting {
    use super::*;

    #[test]
    fn when_it_is_optional_then_null_is_no_value_of_its_own() {
        let read = setting(
            &json!({ "description": "Draws it", "type": ["boolean", "null"], "default": true }),
            &json!({}),
        );
        assert_eq!(read.name, "a");
        assert_eq!(read.description.as_deref(), Some("Draws it"));
        assert_eq!(read.default, Some(json!(true)));
        assert_eq!(read.kind, Kind::Switch);
        assert!(read.accepts_null && !read.is_required && !read.is_outdated);
    }

    #[test]
    fn when_it_refers_to_a_definition_then_its_own_description_counts() {
        let definitions = json!({ "Style": { "description": "All styles", "oneOf": [
            { "description": "Round", "const": "Rounded" },
            { "const": "Square", "deprecated": true },
        ] } });
        let part = json!({ "description": "The corners", "deprecated": true,
            "anyOf": [{ "$ref": "#/$defs/Style" }, { "type": "null" }] });
        let read = setting(&part, &definitions);
        assert_eq!(read.description.as_deref(), Some("The corners"));
        assert!(read.accepts_null && read.is_outdated);
        assert_eq!(values(&read.kind), ["Rounded", "Square"]);
        let Kind::Choice { choices } = read.kind else {
            unreachable!()
        };
        assert_eq!(choices[0].description.as_deref(), Some("Round"));
        assert!(choices[1].is_outdated);
    }

    #[test]
    fn when_its_default_is_none_of_its_values_then_there_is_no_default() {
        let part = json!({ "type": "object", "properties": {}, "default": "Dark" });
        assert_eq!(setting(&part, &json!({})).default, None);
    }

    #[test]
    fn when_a_group_needs_it_then_that_is_told() {
        let schema = json!({ "properties": { "a": {}, "b": {} }, "required": ["b"] });
        let needed: Vec<_> = read(&schema).iter().map(|one| one.is_required).collect();
        assert_eq!(needed, [false, true]);
    }
}

/// The kinds of values.
mod given_a_type {
    use super::*;

    #[test]
    fn when_a_number_names_its_format_then_the_limits_are_known() {
        let number = |smallest, largest| Kind::Number {
            is_whole: true,
            smallest: Some(smallest),
            largest: Some(largest),
        };
        assert_eq!(
            kind(&json!({ "type": "integer", "format": "uint8" })),
            number(0.0, 255.0)
        );
        assert_eq!(
            kind(&json!({ "type": "integer", "format": "uint8", "minimum": 1, "maximum": 9 })),
            number(1.0, 9.0)
        );
        assert_eq!(
            kind(&json!({ "type": "number", "format": "float" })),
            Kind::Number {
                is_whole: false,
                smallest: None,
                largest: None
            }
        );
    }

    #[test]
    fn when_a_colour_can_be_written_in_two_ways_then_it_is_a_colour() {
        let part = json!({ "anyOf": [
            { "type": "object", "properties": { "r": { "type": "integer" }, "g": { "type": "integer" }, "b": { "type": "integer" } } },
            { "type": "string", "format": "color-hex" },
        ] });
        assert_eq!(kind(&part), Kind::Colour);
    }

    #[test]
    fn when_only_one_alternative_is_left_then_it_is_this_one() {
        assert_eq!(
            kind(&json!({ "oneOf": [{ "type": "string", "format": "path" }] })),
            Kind::Path
        );
        assert_eq!(values(&kind(&json!({ "enum": [1, 2] }))), [1, 2]);
    }

    #[test]
    fn when_alternatives_are_fixed_values_and_others_then_the_fixed_ones_are_one_choice() {
        let part = json!({ "oneOf": [
            { "const": "Linear" }, { "const": "Ease" },
            { "title": "Own", "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 },
        ] });
        let Kind::Variants { variants } = kind(&part) else {
            panic!("no variants")
        };
        assert_eq!(variants.len(), 2);
        assert_eq!(values(&variants[0].kind), ["Linear", "Ease"]);
        assert_eq!(variants[1].title.as_deref(), Some("Own"));
        assert!(matches!(
            variants[1].kind,
            Kind::List {
                fewest: Some(4),
                most: Some(4),
                ..
            }
        ));
    }

    #[test]
    fn when_a_variant_has_settings_in_two_places_then_it_has_all_of_them() {
        let definitions = json!({ "Theme": { "type": "object", "required": ["name"],
            "properties": { "name": { "type": "string" } } } });
        let part = json!({ "type": "object", "properties": { "palette": { "const": "One" } },
            "$ref": "#/$defs/Theme", "required": ["palette"] });
        let Kind::Group { settings, .. } = setting(&part, &definitions).kind else {
            panic!("no group")
        };
        let names: Vec<_> = settings
            .iter()
            .map(|one| (one.name.as_str(), one.is_required))
            .collect();
        assert_eq!(names, [("palette", true), ("name", true)]);
    }

    #[test]
    fn when_names_are_free_then_it_is_a_map() {
        let text = || Box::new(Kind::Text);
        assert_eq!(
            kind(&json!({ "type": "object", "additionalProperties": { "type": "string" } })),
            Kind::Map {
                has_numbers_as_names: false,
                item: text()
            }
        );
        assert_eq!(
            kind(&json!({ "type": "object", "additionalProperties": false,
                "patternProperties": { "^\\d+$": { "type": "string" } } })),
            Kind::Map {
                has_numbers_as_names: true,
                item: text()
            }
        );
    }
}

/// Parts that a newer version of a program could have.
mod given_something_unknown {
    use super::*;

    #[test]
    fn when_it_is_read_then_nothing_is_said_about_its_values() {
        for part in [
            json!({}),
            json!(true),
            json!({ "$ref": "https://example.com/schema" }),
            json!({ "$ref": "#/$defs/Missing" }),
            json!({ "type": ["string", "integer"] }),
            json!({ "type": "object", "patternProperties": { "^x": { "type": "string" } } }),
            json!({ "type": "array", "prefixItems": [{ "type": "string" }, { "type": "integer" }] }),
            json!({ "type": "array" }),
        ] {
            assert_eq!(kind(&part), Kind::Other, "{part}");
        }
    }

    #[test]
    fn when_a_definition_contains_itself_then_reading_ends() {
        let definitions = json!({ "Tree": { "type": "object", "properties": {
            "left": { "$ref": "#/$defs/Tree" } } } });
        let Kind::Group { settings, .. } =
            setting(&json!({ "$ref": "#/$defs/Tree" }), &definitions).kind
        else {
            panic!("no group")
        };
        assert_eq!(settings[0].kind, Kind::Other);
    }

    #[test]
    fn when_the_schema_is_nonsense_then_there_are_no_settings() {
        for schema in [json!(null), json!([]), json!({ "properties": 7 })] {
            assert_eq!(read(&schema), []);
        }
    }
}

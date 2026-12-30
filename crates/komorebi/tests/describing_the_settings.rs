//! Tests how the settings of komorebi are described, with an invented schema in the same form.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used, clippy::panic)]

use std::ffi::OsStr;
use std::sync::Arc;
use std::time::Duration;

use komorebi::{Komorebi, Komorebic, SettingsProgram};
use programs::{CommandRunner, Finished, RunError};
use schema::{Kind, Setting, check};
use serde_json::{Value, json};

/// The invented schema.
const SCHEMA: &str = include_str!("../../../tests/fixtures/schema.json");

/// Prints the same for every command.
struct Prints(&'static str);

impl CommandRunner for Prints {
    fn run(&self, _: &OsStr, arguments: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        assert_eq!(arguments, ["static-config-schema"]);
        Ok(Finished {
            is_success: true,
            output: self.0.into(),
            errors: Vec::new(),
        })
    }
}

/// Describes the settings of a komorebi that prints this schema.
fn describe(schema: &'static str) -> Result<Vec<Setting>, String> {
    let komorebic = Komorebic::new("komorebic", Arc::new(Prints(schema)));
    Komorebi::new(komorebic, None)
        .describe()
        .map_err(|error| error.to_string())
}

/// Everything that is wrong with these settings.
fn problems(settings: &Value) -> Vec<String> {
    let kind = Kind::Group {
        settings: describe(SCHEMA).unwrap(),
        refuses_others: false,
    };
    check(&kind, settings)
        .iter()
        .map(|problem| format!("{}: {}", problem.path, problem.message))
        .collect()
}

/// Settings with these options for the layout of one workspace.
fn with_options(options: &Value) -> Value {
    json!({ "monitors": [{ "workspaces": [{ "name": "a", "layout_options": options }] }] })
}

/// Finds a part that nobody understood, and returns the way to it.
fn unknown(settings: &[Setting]) -> Vec<String> {
    /// Looks into one kind.
    fn inside(kind: &Kind) -> Vec<String> {
        match kind {
            Kind::Group { settings, .. } => unknown(settings),
            Kind::List { item, .. } | Kind::Map { item, .. } => inside(item),
            Kind::Variants { variants } => {
                variants.iter().flat_map(|one| inside(&one.kind)).collect()
            }
            Kind::Other => vec![String::new()],
            _ => Vec::new(),
        }
    }
    settings
        .iter()
        .flat_map(|setting| {
            let parts = inside(&setting.kind);
            parts
                .into_iter()
                .map(|part| format!("{}.{part}", setting.name))
        })
        .collect()
}

/// A schema in the form of komorebi.
mod given_a_schema {
    use super::*;

    #[test]
    fn when_it_is_described_then_every_part_is_understood() {
        let settings = describe(SCHEMA).unwrap();
        assert!(settings.len() > 20);
        assert_eq!(unknown(&settings), [""; 0]);
    }

    #[test]
    fn when_a_list_has_fewer_than_five_ratios_then_it_is_fine() {
        assert_eq!(
            problems(&with_options(&json!({ "column_ratios": [0.6] }))),
            [""; 0]
        );
        assert_eq!(
            problems(&with_options(&json!({ "row_ratios": [0.05] }))),
            [
                "monitors[0].workspaces[0].layout_options.row_ratios[0]: It has to be a number from 0.1 to 0.9."
            ]
        );
    }

    #[test]
    fn when_a_count_would_crash_komorebi_then_it_is_a_problem() {
        for options in [
            with_options(&json!({ "grid": { "rows": 0 } })),
            with_options(&json!({ "scrolling": { "columns": 0 } })),
            json!({ "animation": { "enabled": true, "fps": 0 } }),
        ] {
            let found = problems(&options);
            assert_eq!(found.len(), 1);
            assert!(found[0].contains("a whole number from 1 to"), "{found:?}");
        }
    }

    #[test]
    fn when_an_animation_has_an_own_curve_then_it_is_a_plain_list() {
        let animation = |style: Value| json!({ "animation": { "enabled": true, "style": style } });
        assert_eq!(problems(&animation(json!([0.1, 0.2, 0.3, 1]))), [""; 0]);
        assert_eq!(
            problems(&animation(json!({ "movement": [0.1, 0.2, 0.3, 1] }))),
            [""; 0]
        );
        assert_eq!(problems(&animation(json!([0.1, 0.2, 0.3]))).len(), 1);
        assert_eq!(
            problems(&animation(json!({ "CubicBezier": [0, 0, 1, 1] }))).len(),
            1
        );
    }

    #[test]
    fn when_a_setting_is_a_path_then_that_is_known() {
        let settings = describe(SCHEMA).unwrap();
        let paths = settings
            .iter()
            .find(|one| one.name == "app_specific_configuration_path");
        let Kind::Variants { variants } = &paths.unwrap().kind else {
            panic!("no variants")
        };
        assert_eq!(variants[0].kind, Kind::Path);
    }
}

/// An answer that is no schema.
mod given_an_answer_that_is_no_json {
    use super::*;

    #[test]
    fn when_the_settings_are_described_then_the_user_hears_about_the_version() {
        let sentence = describe("usage: komorebic").unwrap_err();
        assert!(
            sentence.starts_with("Dapple can't show the settings"),
            "{sentence}"
        );
        assert!(sentence.contains("too new"), "{sentence}");
    }
}

//! Tests what is found in settings and files that komorebi would refuse, with invented answers.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use komorebi::{Komorebi, Komorebic, SettingsProgram};
use programs::{CommandRunner, Finished, RunError};
use serde_json::{Value, json};

/// Prints the invented schema, and answers every other command with a fixed result.
struct Answers {
    /// Whether the other commands end well.
    is_success: bool,
    /// What they print as errors.
    errors: &'static str,
}

impl CommandRunner for Answers {
    fn run(&self, _: &OsStr, arguments: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        if arguments == ["static-config-schema"] {
            return Ok(Finished {
                is_success: true,
                output: include_bytes!("../../../tests/fixtures/schema.json").to_vec(),
                errors: Vec::new(),
            });
        }
        if arguments == ["--version"] {
            return Ok(Finished {
                is_success: true,
                output: b"komorebic 0.1.41\n".to_vec(),
                errors: Vec::new(),
            });
        }
        assert!(
            arguments == ["state"] || arguments == ["check", "--komorebi-config", "C:\\a b.tmp"]
        );
        Ok(Finished {
            is_success: self.is_success,
            output: b"secret titles".to_vec(),
            errors: self.errors.into(),
        })
    }
}

/// komorebi with these answers.
fn komorebi(is_success: bool, errors: &'static str) -> Komorebi {
    let runner = Arc::new(Answers { is_success, errors });
    Komorebi::new(Komorebic::new("komorebic", runner), None)
}

/// Everything that is wrong with these settings, as text.
fn problems(settings: &Value) -> Vec<String> {
    let problems = komorebi(true, "").find_problems(settings).unwrap();
    problems
        .iter()
        .map(|problem| format!("{}: {}", problem.path, problem.message))
        .collect()
}

/// Everything that these settings probably don't do as they were meant, as text.
fn hints(settings: &Value) -> Vec<String> {
    let hints = komorebi(true, "").find_hints(settings).unwrap();
    hints
        .iter()
        .map(|hint| format!("{}: {}", hint.path, hint.message))
        .collect()
}

/// Settings that komorebi accepts.
mod given_accepted_settings {
    use super::*;

    #[test]
    fn when_the_schema_address_fits_the_installed_version_then_nothing_is_said_about_it() {
        for address in ["https://a.b/v0.1.41/schema.json", "https://a.b/schema.json"] {
            assert_eq!(hints(&json!({ "$schema": address })), [""; 0]);
        }
    }

    #[test]
    fn when_the_schema_address_belongs_to_another_version_then_both_are_named() {
        let hints = hints(&json!({ "$schema": "https://a.b/v0.1.40/schema.json" }));
        assert_eq!(hints.len(), 1);
        assert!(hints[0].starts_with(
            "$schema: This is the address for komorebi 0.1.40, but 0.1.41 is installed."
        ));
    }

    #[test]
    fn when_a_name_is_misspelled_then_it_is_said() {
        let hints = hints(&json!({ "border_widht": 4 }));
        assert_eq!(hints.len(), 1);
        assert!(hints[0].starts_with("border_widht: Nothing here has this name"));
    }
}

/// Settings with values.
mod given_settings {
    use super::*;

    #[test]
    fn when_everything_fits_then_there_is_no_problem() {
        let settings = json!({
            "border_width": 4,
            "ignore_rules": [{ "kind": "Title", "id": "^(a|b)$", "matching_strategy": "Regex" }],
            "unknown": "("
        });
        assert_eq!(problems(&settings), Vec::<String>::new());
    }

    #[test]
    fn when_a_value_has_the_wrong_kind_then_the_schema_finds_it() {
        let found = problems(&json!({ "border_width": "wide" }));
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("border_width: "), "{found:?}");
    }

    #[test]
    fn when_a_pattern_is_wrong_then_its_place_and_the_reason_are_named() {
        let settings = json!({ "ignore_rules": [
            { "kind": "Title", "id": "(", "matching_strategy": "Equals" },
            [{ "kind": "Title", "id": "(", "matching_strategy": "Regex" }]
        ]});
        assert_eq!(
            problems(&settings),
            [
                "ignore_rules[1][0].id: This is no regular expression that komorebi can read: unclosed group."
            ]
        );
    }

    #[test]
    fn when_a_list_holds_only_patterns_then_each_is_read() {
        let found = problems(&json!({ "object_name_change_title_ignore_list": ["ok", "[", "*"] }));
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].starts_with("object_name_change_title_ignore_list[1]: "));
    }
}

/// A finished file, which komorebi reads itself.
mod given_a_file {
    use super::*;

    /// Lets komorebi check a file. A refusal is returned as its sentence.
    fn check(is_success: bool, errors: &'static str) -> Result<(), String> {
        komorebi(is_success, errors)
            .check_file(Path::new("C:\\a b.tmp"))
            .map_err(|error| error.to_string())
    }

    #[test]
    fn when_komorebi_accepts_it_then_it_is_fine() {
        assert_eq!(check(true, ""), Ok(()));
    }

    #[test]
    fn when_komorebi_refuses_it_then_its_reason_is_told_without_places_in_its_code() {
        let errors = "note\r\nError: invalid type at line 3\r\nLocation:\r\n    main.rs:1\r\n";
        assert_eq!(
            check(false, errors),
            Err("komorebi refuses the settings. Its reason: invalid type at line 3".to_owned())
        );
    }

    #[test]
    fn when_komorebi_gives_no_reason_then_that_is_said() {
        assert!(check(false, "").unwrap_err().contains("doesn't say why"));
    }
}

/// komorebi itself.
mod given_komorebi {
    use super::*;

    #[test]
    fn when_it_is_asked_for_its_state_then_only_the_success_counts() {
        assert!(komorebi(true, "").is_running().unwrap());
        assert!(!komorebi(false, "").is_running().unwrap());
    }
}

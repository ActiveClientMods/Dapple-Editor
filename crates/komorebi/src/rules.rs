//! Checks the patterns in rules. komorebi ignores a rule with a wrong one, and says nothing about it.

use document::{Step, ValuePath};
use regex::Regex;
use schema::Problem;
use serde_json::Value;

/// A setting whose texts are patterns without a rule around them.
const PATTERNS: &str = "object_name_change_title_ignore_list";

/// Finds all patterns that can't be read. komorebi uses the same library for them.
pub fn find_wrong_patterns(settings: &Value) -> Vec<Problem> {
    let mut problems = Vec::new();
    walk(&mut Vec::new(), settings, false, &mut problems);
    problems
}

/// Looks at a value and everything inside of it.
fn walk(steps: &mut Vec<Step>, value: &Value, are_patterns: bool, problems: &mut Vec<Problem>) {
    match value {
        Value::String(pattern) if are_patterns => check(steps, pattern, problems),
        Value::Array(values) => {
            for (index, value) in values.iter().enumerate() {
                steps.push(index.into());
                walk(steps, value, are_patterns, problems);
                steps.pop();
            }
        }
        Value::Object(values) => {
            let is_pattern = values.get("matching_strategy") == Some(&Value::from("Regex"));
            for (name, value) in values {
                steps.push(name.as_str().into());
                let are_patterns = name == PATTERNS || (is_pattern && name == "id");
                walk(steps, value, are_patterns, problems);
                steps.pop();
            }
        }
        _ => {}
    }
}

/// Reads a pattern, and adds a problem if that fails.
fn check(steps: &[Step], pattern: &str, problems: &mut Vec<Problem>) {
    let Err(error) = Regex::new(pattern) else {
        return;
    };
    // The error shows the pattern over several lines, with the reason at the end
    let error = error.to_string();
    let reason = error
        .lines()
        .find_map(|line| line.trim().strip_prefix("error: "))
        .unwrap_or("it is too long");
    problems.push(Problem {
        path: ValuePath::new(steps.to_vec()),
        message: format!("This is no regular expression that komorebi can read: {reason}."),
    });
}

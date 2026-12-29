//! Finds what differs between two versions of the values.

use serde_json::Value;

use crate::path::{Step, ValuePath};

/// One value that differs.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// Where it is. Positions in lists are the same in both versions.
    pub path: ValuePath,
    /// The value in the first version, if it has one.
    pub before: Option<Value>,
    /// The value in the second version, if it has one.
    pub after: Option<Value>,
}

/// Finds the changes between two versions, in their order in the file. New values come last.
///
/// Objects are followed to the value inside of them that differs. So are lists as long as both have
/// the same length. Otherwise nobody can tell which elements belong together, and the whole list
/// counts as one change.
pub fn find_changes(before: &Value, after: &Value) -> Vec<Change> {
    let mut changes = Vec::new();
    compare(&mut Vec::new(), Some(before), Some(after), &mut changes);
    changes
}

/// Compares the values at one place and adds what differs.
fn compare(
    steps: &mut Vec<Step>,
    before: Option<&Value>,
    after: Option<&Value>,
    changes: &mut Vec<Change>,
) {
    if before == after {
        return;
    }
    let mut inside = |step: Step, before: Option<&Value>, after: Option<&Value>| {
        steps.push(step);
        compare(steps, before, after, changes);
        steps.pop();
    };
    match (before, after) {
        (Some(Value::Object(before)), Some(Value::Object(after))) => {
            for (name, value) in before {
                inside(name.as_str().into(), Some(value), after.get(name));
            }
            for (name, value) in after.iter().filter(|(name, _)| !before.contains_key(*name)) {
                inside(name.as_str().into(), None, Some(value));
            }
        }
        (Some(Value::Array(before)), Some(Value::Array(after))) if before.len() == after.len() => {
            for (index, (before, after)) in before.iter().zip(after).enumerate() {
                inside(index.into(), Some(before), Some(after));
            }
        }
        _ => changes.push(Change {
            path: ValuePath::new(steps.clone()),
            before: before.cloned(),
            after: after.cloned(),
        }),
    }
}

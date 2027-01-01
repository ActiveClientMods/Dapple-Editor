//! Short forms that all tests of this crate use.

// Each test file is a crate of its own and uses only some of these
#![allow(dead_code, clippy::unwrap_used)]

use document::{Document, Draft, Edit, EditError, Step, ValuePath};
use serde_json::Value;

/// Opens a text. Fails the test if it can't be read.
pub fn draft(text: &str) -> Draft {
    Draft::new(Document::from_bytes(text.as_bytes()).unwrap())
}

/// Reads a path like `monitors.0.name`. Numbers are positions in a list.
pub fn path(path: &str) -> ValuePath {
    let step = |step: &str| match step.parse::<usize>() {
        Ok(index) => Step::Index(index),
        Err(_) => Step::from(step),
    };
    ValuePath::new(
        path.split('.')
            .filter(|step| !step.is_empty())
            .map(step)
            .collect(),
    )
}

/// Sets a value.
pub fn set(draft: &mut Draft, at: &str, value: Value) -> Result<(), EditError> {
    draft.apply(Edit::Set {
        path: path(at),
        value,
    })
}

/// Adds an element to a list.
pub fn insert(draft: &mut Draft, at: &str, value: Value) -> Result<(), EditError> {
    draft.apply(Edit::Insert {
        path: path(at),
        value,
    })
}

/// Removes a value.
pub fn remove(draft: &mut Draft, at: &str) -> Result<(), EditError> {
    draft.apply(Edit::Remove { path: path(at) })
}

/// Brings a place back to how it is in the original.
pub fn restore(draft: &mut Draft, at: &str) -> Result<(), EditError> {
    draft.apply(Edit::Restore { path: path(at) })
}

/// The text after setting a value.
pub fn after_set(text: &str, at: &str, value: Value) -> String {
    let mut draft = draft(text);
    set(&mut draft, at, value).unwrap();
    draft.document().text().to_owned()
}

/// The text after adding an element to a list.
pub fn after_insert(text: &str, at: &str, value: Value) -> String {
    let mut draft = draft(text);
    insert(&mut draft, at, value).unwrap();
    draft.document().text().to_owned()
}

/// The text after removing a value.
pub fn after_remove(text: &str, at: &str) -> String {
    let mut draft = draft(text);
    remove(&mut draft, at).unwrap();
    draft.document().text().to_owned()
}

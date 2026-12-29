//! A change that the window asks for.

use document::{Edit, Step, ValuePath};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// One step on the way to a setting: a name, or a position in a list counted from 0.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum PathStep {
    /// A position.
    Index(usize),
    /// A name.
    Name(String),
}

/// A change of one setting.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum SettingsEdit {
    /// Gives a setting this value. Groups that are missing on the way are created.
    Set {
        /// The way to it.
        path: Vec<PathStep>,
        /// The new value.
        value: Value,
    },
    /// Adds an element to a list. Later ones move back by one.
    Insert {
        /// The way to its position.
        path: Vec<PathStep>,
        /// The new element.
        value: Value,
    },
    /// Takes a setting out of the file.
    Remove {
        /// The way to it.
        path: Vec<PathStep>,
    },
    /// Gives up the changes of one setting. It is then as on the disk.
    Restore {
        /// The way to it.
        path: Vec<PathStep>,
    },
}

/// Turns the steps of the window into a path of the document.
fn to_path(steps: Vec<PathStep>) -> ValuePath {
    let steps = steps.into_iter().map(|step| match step {
        PathStep::Index(index) => Step::Index(index),
        PathStep::Name(name) => Step::Name(name),
    });
    ValuePath::new(steps.collect())
}

/// Turns a path of the document into steps for the window.
pub fn to_steps(path: &ValuePath) -> Vec<PathStep> {
    let steps = path.steps().iter().map(|step| match step {
        Step::Index(index) => PathStep::Index(*index),
        Step::Name(name) => PathStep::Name(name.clone()),
    });
    steps.collect()
}

impl From<SettingsEdit> for Edit {
    fn from(edit: SettingsEdit) -> Self {
        match edit {
            SettingsEdit::Set { path, value } => Self::Set {
                path: to_path(path),
                value,
            },
            SettingsEdit::Insert { path, value } => Self::Insert {
                path: to_path(path),
                value,
            },
            SettingsEdit::Remove { path } => Self::Remove {
                path: to_path(path),
            },
            SettingsEdit::Restore { path } => Self::Restore {
                path: to_path(path),
            },
        }
    }
}

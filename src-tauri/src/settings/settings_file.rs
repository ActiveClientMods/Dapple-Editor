//! What the window shows of a settings file.

use std::path::Path;

use document::{Change, Draft};
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

use super::settings_edit::{PathStep, to_steps};

/// A settings file, as the window shows it.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SettingsFile {
    /// Where it is.
    pub path: String,
    /// Its text, with all changes. Bytes that are no text are replaced by a mark.
    pub text: String,
    /// What can be done with it.
    pub content: Content,
}

/// Whether the settings can be edited.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum Content {
    /// They can.
    #[serde(rename_all = "camelCase")]
    Editable {
        /// The settings with all changes.
        current: Value,
        /// The settings as they are on the disk.
        saved: Value,
        /// What differs between the two.
        changes: Vec<SettingChange>,
        /// Whether there is a change to take back.
        can_undo: bool,
        /// Whether there is an undone change to bring back.
        can_redo: bool,
    },
    /// Something has to be corrected in a text editor first.
    Broken {
        /// A sentence for the user that says what is wrong and what to do.
        message: String,
        /// The line, counted from 1.
        line: Option<usize>,
    },
}

/// One setting that saving changes.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SettingChange {
    /// The way to it.
    pub path: Vec<PathStep>,
    /// Its value on the disk, or nothing if it isn't there.
    pub before: Option<Value>,
    /// Its new value, or nothing if it goes away.
    pub after: Option<Value>,
}

impl From<Change> for SettingChange {
    fn from(change: Change) -> Self {
        Self {
            path: to_steps(&change.path),
            before: change.before,
            after: change.after,
        }
    }
}

impl SettingsFile {
    /// Shows a draft of the file at `path`.
    pub fn editable(path: &Path, draft: &Draft) -> Self {
        Self {
            path: path.display().to_string(),
            text: draft.document().text().to_owned(),
            content: Content::Editable {
                current: draft.document().value(),
                saved: draft.original().value(),
                changes: draft.changes().into_iter().map(Into::into).collect(),
                can_undo: draft.can_undo(),
                can_redo: draft.can_redo(),
            },
        }
    }

    /// Shows a file that can't be edited, and why.
    pub fn broken(path: &Path, content: &[u8], message: String, line: Option<usize>) -> Self {
        Self {
            path: path.display().to_string(),
            text: String::from_utf8_lossy(content).into_owned(),
            content: Content::Broken { message, line },
        }
    }
}

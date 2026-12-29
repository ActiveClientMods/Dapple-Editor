//! One change to a document, and why a change can fail.

use serde_json::Value;

use crate::path::ValuePath;

/// One change that a person makes.
#[derive(Debug, Clone, PartialEq)]
pub enum Edit {
    /// Gives a place this value. Objects that are missing on the way there are created.
    Set {
        /// The place to change.
        path: ValuePath,
        /// The new value.
        value: Value,
    },
    /// Adds an element to a list. Later elements move back by one.
    Insert {
        /// The position of the new element. The length of the list adds it at the end.
        path: ValuePath,
        /// The new element.
        value: Value,
    },
    /// Removes a value together with its name.
    Remove {
        /// The place to remove.
        path: ValuePath,
    },
    /// Makes a place as it was in the original, with its comments. What wasn't there goes away.
    Restore {
        /// The place to restore. Positions in lists count as in the original.
        path: ValuePath,
    },
}

impl Edit {
    /// The place that the change is about.
    #[must_use]
    pub fn path(&self) -> &ValuePath {
        match self {
            Self::Set { path, .. }
            | Self::Insert { path, .. }
            | Self::Remove { path }
            | Self::Restore { path } => path,
        }
    }
}

/// Why a change was not made. The draft is then the same as before.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EditError {
    /// The path leads nowhere, or through a value that holds no other values.
    #[error(
        "The file has no place called \"{path}\", so nothing was changed. Open the file again and repeat the change."
    )]
    NoSuchPlace {
        /// The path that was asked for.
        path: ValuePath,
    },
    /// The new text would have differed in more than the change. See [`crate::guard`].
    #[error(
        "Dapple can't change \"{path}\" without touching other parts of the file, so nothing was changed. Change it in a text editor and open the file again."
    )]
    TouchesMore {
        /// The place that was to be changed.
        path: ValuePath,
    },
}

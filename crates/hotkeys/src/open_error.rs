//! What makes it impossible to edit the hotkeys of a file.

use crate::whkd::WhkdMistake;

/// Reads the content of a file as text.
pub fn read_utf8(content: &[u8]) -> Result<&str, OpenError> {
    std::str::from_utf8(content).map_err(|error| {
        let before = &content[..error.valid_up_to()];
        OpenError::NotUtf8 {
            line: before.iter().filter(|byte| **byte == b'\n').count() + 1,
        }
    })
}

/// Why the hotkeys of a file can't be edited.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OpenError {
    /// The text has another encoding.
    #[error(
        "The file is not saved as UTF-8. Save it with that encoding in a text editor and open it again."
    )]
    NotUtf8 {
        /// The first line that can't be read, counted from 1.
        line: usize,
    },
    /// It is for version 1, which writes hotkeys in another way.
    #[error("The script is for version 1 of AutoHotkey. Dapple only edits scripts for version 2.")]
    Old {
        /// The line that says so, counted from 1.
        line: usize,
    },
    /// `whkd` would refuse it, or it means something that Dapple doesn't understand.
    #[error("Dapple can't read line {line}. {mistake}")]
    Whkd {
        /// The line, counted from 1.
        line: usize,
        /// What is wrong.
        mistake: WhkdMistake,
    },
}

impl OpenError {
    /// The line with the reason, counted from 1.
    #[must_use]
    pub fn line(&self) -> usize {
        match self {
            Self::NotUtf8 { line } | Self::Old { line } | Self::Whkd { line, .. } => *line,
        }
    }
}

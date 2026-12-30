//! Lines of a file that `whkd` can't read.

use std::ops::{Range, RangeInclusive};

use super::mistake::WhkdMistake;
use crate::edit::BrokenId;

/// Lines that belong together and that `whkd` can't read.
///
/// `whkd` says nothing about them. It ignores all hotkeys below them, or it doesn't start at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokenPart {
    /// Its text, without the space around it. Its lines end with `\n`.
    pub text: String,
    /// What is wrong.
    pub mistake: WhkdMistake,
    /// A text that `whkd` can read and that surely means the same, if there is one. It is the same text when it
    /// only stands in the wrong place.
    pub suggestion: Option<String>,
    /// The line with the mistake, counted from 1.
    pub line: usize,
    /// Its first and its last line, counted from 0.
    pub(crate) lines: RangeInclusive<usize>,
    /// Where its text is, counted in bytes.
    pub(super) at: Range<usize>,
}

impl BrokenPart {
    /// Names it for a change.
    #[must_use]
    pub fn id(&self) -> BrokenId {
        BrokenId {
            first: *self.lines.start(),
            text: self.text.clone(),
        }
    }
}

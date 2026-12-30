//! A hotkey in a file.

use std::ops::{Range, RangeInclusive};

use crate::keys::Keys;

/// What a hotkey does.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Action {
    /// It runs one command of `komorebic`, without the name of the program.
    Command(String),
    /// It runs other code, which can have several lines.
    Code(String),
    /// It does the same as the next hotkey, as nothing else is written between them.
    LikeNext,
    /// It calls a function that is written below it. Only a text editor can change that.
    Function,
    /// It does something else for each program. The text has one line for each of them, without the brackets
    /// around all. Only `whkd` has this.
    PerProgram(String),
}

/// A hotkey with its places in the file, counted in bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotkey {
    /// What makes it run.
    pub keys: Keys,
    /// What it does.
    pub action: Action,
    /// When it works, as code. Without a condition, it always does.
    pub condition: Option<String>,
    /// The comment behind it, or right above it.
    pub note: Option<String>,
    /// Where its keys are.
    pub(crate) keys_at: Range<usize>,
    /// Where its code is, with all brackets. It is empty if it has none.
    pub(crate) code_at: Range<usize>,
    /// The first and the last of its lines.
    pub(crate) lines: RangeInclusive<usize>,
}

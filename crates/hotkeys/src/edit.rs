//! Changes of single hotkeys, and what every kind of file has to watch out for.

use std::ops::Range;

use crate::hotkey::{Action, Hotkey};
use crate::keys::KeysError;
use crate::whkd::WhkdMistake;

/// Names a hotkey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotkeyId {
    /// Its position in the file.
    pub index: usize,
    /// Its keys as they are written there. They have to fit, so nobody changes another one by accident.
    pub keys: String,
}

/// Names lines that `whkd` can't read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokenId {
    /// The first of them, counted from 0.
    pub first: usize,
    /// Their text. It has to fit, so nobody changes other lines by accident.
    pub text: String,
}

/// What a hotkey should do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewAction {
    /// Run a command of `komorebic`, without the name of the program.
    Command(String),
    /// Run other code. In a script, several lines get brackets around them if they have none.
    Code(String),
    /// Do something else for each program, with one line such as `notepad : komorebic close`. Only `whkd` has
    /// this.
    PerProgram(String),
}

/// One change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// Gives a hotkey other keys.
    SetKeys {
        /// The hotkey.
        hotkey: HotkeyId,
        /// The keys as somebody typed them.
        keys: String,
    },
    /// Lets a hotkey do something else.
    SetAction {
        /// The hotkey.
        hotkey: HotkeyId,
        /// What it does.
        action: NewAction,
    },
    /// Removes a hotkey.
    Remove {
        /// The hotkey.
        hotkey: HotkeyId,
    },
    /// Adds a hotkey.
    Add {
        /// The one that it follows. It works under the same condition. Without one, it always works.
        after: Option<HotkeyId>,
        /// The keys as somebody typed them.
        keys: String,
        /// What it does.
        action: NewAction,
    },
    /// Replaces lines that `whkd` can't read.
    Correct {
        /// The lines.
        broken: BrokenId,
        /// The new ones, which `whkd` has to understand. Without a text, the lines are removed.
        text: String,
    },
}

/// What a hotkey is about, without its places in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meaning {
    /// Its keys as a script writes them.
    pub keys: String,
    /// What it does.
    pub action: Action,
    /// When it works.
    pub condition: Option<String>,
}

impl From<&Hotkey> for Meaning {
    fn from(hotkey: &Hotkey) -> Self {
        Self {
            keys: hotkey.keys.to_script(),
            action: hotkey.action.clone(),
            condition: hotkey.condition.clone(),
        }
    }
}

/// A new text for one place, and what the hotkeys have to be afterwards.
pub struct Plan {
    /// The place in the old text.
    pub at: Range<usize>,
    /// The new text for it.
    pub text: String,
    /// All hotkeys afterwards.
    pub expected: Vec<Meaning>,
}

impl Plan {
    /// Puts the new text in its place.
    pub fn write(&self, text: &str) -> String {
        let mut text = text.to_owned();
        text.replace_range(self.at.clone(), &self.text);
        text
    }
}

/// What all hotkeys are about.
pub fn meanings(hotkeys: &[Hotkey]) -> Vec<Meaning> {
    hotkeys.iter().map(Meaning::from).collect()
}

/// Finds a hotkey. If the file changed since, the only one with the same keys is meant.
pub fn find_hotkey(text: &str, hotkeys: &[Hotkey], id: &HotkeyId) -> Result<usize, EditError> {
    let is_it = |hotkey: &Hotkey| text[hotkey.keys_at.clone()] == id.keys;
    if hotkeys.get(id.index).is_some_and(is_it) {
        return Ok(id.index);
    }
    let mut found = (0..hotkeys.len()).filter(|index| is_it(&hotkeys[*index]));
    match (found.next(), found.next()) {
        (Some(index), None) => Ok(index),
        _ => Err(EditError::Gone),
    }
}

/// How the lines of a text end.
pub fn line_ending(text: &str) -> &'static str {
    match text.find('\n') {
        Some(at) if !text[..at].ends_with('\r') => "\n",
        _ => "\r\n",
    }
}

/// Reads a command that somebody wrote, with or without the name of the program.
pub fn read_command(command: &str) -> Result<&str, EditError> {
    let command = command.trim();
    let (first, rest) = command
        .split_once(char::is_whitespace)
        .unwrap_or((command, ""));
    let command = match first {
        "komorebic" | "komorebic.exe" => rest.trim(),
        _ => command,
    };
    if command.is_empty() {
        Err(EditError::NoAction)
    } else if command.contains(['\n', '\r']) {
        Err(EditError::SeveralLines)
    } else {
        Ok(command)
    }
}

/// Why a change wasn't made. The file is then as before.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EditError {
    /// The keys can't be understood.
    #[error("{0}")]
    Keys(#[from] KeysError),
    /// Another hotkey has the same keys under the same condition.
    #[error("{0} already belongs to another hotkey. Use other keys, or change that one first.")]
    Taken(String),
    /// The hotkey isn't in the file any more.
    #[error("This hotkey isn't in the file any more, so nothing was changed.")]
    Gone,
    /// Nothing says what the hotkey should do.
    #[error("Choose what the hotkey does first.")]
    NoAction,
    /// A command has several lines.
    #[error("A command has only one line. Use your own code for more.")]
    SeveralLines,
    /// The code belongs to a function below the hotkey.
    #[error("This hotkey calls the function below it. Change that in a text editor.")]
    Function,
    /// A comment would be lost.
    #[error(
        "There is a comment between the keys and the code, which would be lost. Change this one in a text editor."
    )]
    CommentBetween,
    /// Afterwards, the script would mean something else in another place too.
    #[error(
        "Nothing was changed, as it would also change other hotkeys. Look for a missing bracket or quote, and for \" ;\", which starts a comment."
    )]
    ChangesMore,
    /// Other lines that `whkd` can't read would mean something else afterwards.
    #[error(
        "Correct the lines that whkd can't read first. This change would let whkd use some of them."
    )]
    BrokenFirst,
    /// A file for `whkd` would have no hotkey any more.
    #[error("whkd doesn't start without a hotkey. Add another one before you remove this one.")]
    LastOne,
    /// The code for `whkd` has several lines.
    #[error("whkd runs only one line. Put more into a file of its own and run that.")]
    OneLine,
    /// Something in the code would start a comment.
    #[error(
        "whkd takes everything after \"#\" for a comment. Leave it out, or put the command into a file of its own and run that."
    )]
    CommentSign,
    /// The shell would wait for the end of a text or a bracket.
    #[error(
        "A quote or a bracket isn't closed. The shell would wait for it, and no hotkey would work any more."
    )]
    Open,
    /// `whkd` wouldn't understand it.
    #[error("{0}")]
    Whkd(WhkdMistake),
    /// A script can't do something else for each program in this way.
    #[error("Only whkd has this. A script of AutoHotkey uses #HotIf instead.")]
    OnlyWhkd,
}

//! What the window shows of a file with hotkeys.

use std::path::Path;

use hotkeys::{Action, BrokenId, BrokenPart, Draft, Group, Hotkey, OpenError, Program};
use serde::Serialize;
use ts_rs::TS;

use super::hotkey_edit::{BrokenName, HotkeyName};

/// A file with hotkeys, as the window shows it.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HotkeyFile {
    /// Where it is.
    pub path: String,
    /// The program that it is for.
    pub program: HotkeyProgram,
    /// Its text, with all changes. Bytes that are no text are replaced by a mark.
    pub text: String,
    /// What can be done with it.
    pub content: HotkeyContent,
}

/// A program that runs hotkeys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HotkeyProgram {
    /// `AutoHotkey`, version 2.
    AutoHotkey,
    /// `whkd`.
    Whkd,
}

impl From<Program> for HotkeyProgram {
    fn from(program: Program) -> Self {
        match program {
            Program::AutoHotkey => Self::AutoHotkey,
            Program::Whkd => Self::Whkd,
        }
    }
}

/// Whether the hotkeys can be edited.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum HotkeyContent {
    /// They can.
    #[serde(rename_all = "camelCase")]
    Editable {
        /// The hotkeys with all changes, in the order of the file.
        groups: Vec<HotkeyGroup>,
        /// The lines that the program can't read, in the order of the file.
        broken: Vec<BrokenView>,
        /// The keys of all hotkeys that saving changes, as people read them.
        changes: Vec<String>,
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

/// Lines that `whkd` can't read. It ignores all hotkeys below them, or it doesn't start.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BrokenView {
    /// Names them in a change, and has their text.
    pub name: BrokenName,
    /// The line with the mistake, counted from 1.
    pub line: usize,
    /// A sentence for the user that says what is wrong.
    pub message: String,
    /// A text that surely means the same and that `whkd` can read, if there is one. It is the same text when it
    /// only has to move.
    pub suggestion: Option<String>,
}

impl From<&BrokenPart> for BrokenView {
    fn from(part: &BrokenPart) -> Self {
        let BrokenId { first, text } = part.id();
        Self {
            name: BrokenName { first, text },
            line: part.line,
            message: part.mistake.to_string(),
            suggestion: part.suggestion.clone(),
        }
    }
}

/// Hotkeys that belong together.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HotkeyGroup {
    /// What the comment above them says.
    pub title: Option<String>,
    /// When they work, as code of the script. Without a condition, they always do.
    pub condition: Option<String>,
    /// The hotkeys.
    pub hotkeys: Vec<HotkeyView>,
}

/// One hotkey.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HotkeyView {
    /// Names it in a change.
    pub name: HotkeyName,
    /// Its keys as people read them, one word for each.
    pub words: Vec<String>,
    /// The same keys as one text that can be edited.
    pub text: String,
    /// What it does.
    pub action: HotkeyAction,
    /// The comment behind it, or right above it.
    pub note: Option<String>,
    /// Whether saving changes it.
    pub is_changed: bool,
    /// Whether nobody can write a character any more, as the hotkey always takes it.
    pub takes_character: bool,
}

/// What a hotkey does.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum HotkeyAction {
    /// It runs one command of `komorebic`.
    Command {
        /// The command without the name of the program.
        command: String,
    },
    /// It runs other code.
    Code {
        /// The code, which can have several lines.
        code: String,
    },
    /// It does the same as the next hotkey.
    LikeNext,
    /// It calls a function below it, which only a text editor can change.
    Function,
    /// It does something else for each program. Only `whkd` has this.
    PerProgram {
        /// One line for each program, such as `notepad : komorebic close`.
        lines: String,
    },
}

impl From<&Action> for HotkeyAction {
    fn from(action: &Action) -> Self {
        match action {
            Action::Command(command) => Self::Command {
                command: command.clone(),
            },
            Action::Code(code) => Self::Code {
                code: code.replace("\r\n", "\n"),
            },
            Action::LikeNext => Self::LikeNext,
            Action::Function => Self::Function,
            Action::PerProgram(lines) => Self::PerProgram {
                lines: lines.clone(),
            },
        }
    }
}

impl HotkeyFile {
    /// Shows a draft of the file at `path`.
    pub fn editable(path: &Path, draft: &Draft) -> Self {
        let file = draft.current();
        let edited = draft.edited();
        let hotkey = |(index, hotkey): (usize, &Hotkey)| HotkeyView {
            name: HotkeyName {
                index,
                keys: file.keys_as_written(hotkey).to_owned(),
            },
            words: hotkey.keys.words(),
            text: hotkey.keys.text(),
            action: (&hotkey.action).into(),
            note: hotkey.note.clone(),
            is_changed: edited.positions.contains(&index),
            takes_character: hotkey.condition.is_none() && hotkey.keys.takes_a_character(),
        };
        let group = |group: &Group| HotkeyGroup {
            title: group.title.clone(),
            condition: group.condition.clone(),
            hotkeys: group
                .hotkeys
                .clone()
                .zip(&file.hotkeys()[group.hotkeys.clone()])
                .map(hotkey)
                .collect(),
        };
        Self {
            path: path.display().to_string(),
            program: Program::of(path).into(),
            text: file.text().to_owned(),
            content: HotkeyContent::Editable {
                groups: file.groups().iter().map(group).collect(),
                broken: file.broken().iter().map(BrokenView::from).collect(),
                changes: edited.keys.clone(),
                can_undo: draft.can_undo(),
                can_redo: draft.can_redo(),
            },
        }
    }

    /// Shows a file that can't be edited, and why.
    pub fn broken(path: &Path, content: &[u8], reason: &OpenError) -> Self {
        Self {
            path: path.display().to_string(),
            program: Program::of(path).into(),
            text: String::from_utf8_lossy(content).into_owned(),
            content: HotkeyContent::Broken {
                message: reason.to_string(),
                line: Some(reason.line()),
            },
        }
    }
}

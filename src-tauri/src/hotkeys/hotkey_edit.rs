//! A change of a hotkey that the window asks for.

use hotkeys::{BrokenId, Edit, HotkeyId, NewAction};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Names a hotkey in the file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HotkeyName {
    /// Its position, counted from 0.
    pub index: usize,
    /// Its keys as the file writes them. They have to fit, so nobody changes another one by accident.
    pub keys: String,
}

/// Names lines that `whkd` can't read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BrokenName {
    /// The first of them, counted from 0.
    pub first: usize,
    /// Their text. It has to fit, so nobody changes other lines by accident.
    pub text: String,
}

/// What a hotkey should do.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum NewHotkeyAction {
    /// Run a command of `komorebic`.
    Command {
        /// The command without the name of the program.
        command: String,
    },
    /// Run other code.
    Code {
        /// The code, which can have several lines.
        code: String,
    },
    /// Do something else for each program. Only `whkd` has this.
    PerProgram {
        /// One line for each program, such as `notepad : komorebic close`.
        lines: String,
    },
}

/// A change of one hotkey.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum HotkeyEdit {
    /// Gives it other keys.
    SetKeys {
        /// The hotkey.
        hotkey: HotkeyName,
        /// The keys, such as `Alt + H` or `!h`.
        keys: String,
    },
    /// Lets it do something else.
    SetAction {
        /// The hotkey.
        hotkey: HotkeyName,
        /// What it does.
        action: NewHotkeyAction,
    },
    /// Removes it.
    Remove {
        /// The hotkey.
        hotkey: HotkeyName,
    },
    /// Adds a new one.
    Add {
        /// The one that it follows. It works when that one does. Without one, it always works.
        after: Option<HotkeyName>,
        /// The keys, such as `Alt + H` or `!h`.
        keys: String,
        /// What it does.
        action: NewHotkeyAction,
    },
    /// Replaces lines that `whkd` can't read.
    Correct {
        /// The lines.
        broken: BrokenName,
        /// The new ones, which `whkd` has to understand. Without a text, the lines are removed.
        text: String,
    },
}

impl From<HotkeyName> for HotkeyId {
    fn from(HotkeyName { index, keys }: HotkeyName) -> Self {
        Self { index, keys }
    }
}

impl From<BrokenName> for BrokenId {
    fn from(BrokenName { first, text }: BrokenName) -> Self {
        Self { first, text }
    }
}

impl From<NewHotkeyAction> for NewAction {
    fn from(action: NewHotkeyAction) -> Self {
        match action {
            NewHotkeyAction::Command { command } => Self::Command(command),
            NewHotkeyAction::Code { code } => Self::Code(code),
            NewHotkeyAction::PerProgram { lines } => Self::PerProgram(lines),
        }
    }
}

impl From<HotkeyEdit> for Edit {
    fn from(edit: HotkeyEdit) -> Self {
        match edit {
            HotkeyEdit::SetKeys { hotkey, keys } => Self::SetKeys {
                hotkey: hotkey.into(),
                keys,
            },
            HotkeyEdit::SetAction { hotkey, action } => Self::SetAction {
                hotkey: hotkey.into(),
                action: action.into(),
            },
            HotkeyEdit::Remove { hotkey } => Self::Remove {
                hotkey: hotkey.into(),
            },
            HotkeyEdit::Add {
                after,
                keys,
                action,
            } => Self::Add {
                after: after.map(Into::into),
                keys,
                action: action.into(),
            },
            HotkeyEdit::Correct { broken, text } => Self::Correct {
                broken: broken.into(),
                text,
            },
        }
    }
}

//! A file with hotkeys, whatever program it is for.

use std::path::Path;

use crate::autohotkey::Script;
use crate::edit::{Edit, EditError};
use crate::groups::Group;
use crate::hotkey::Hotkey;
use crate::open_error::OpenError;
use crate::whkd::{BrokenPart, KeyLayout, Whkdrc};

/// A program that runs hotkeys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
    /// `AutoHotkey`, version 2.
    AutoHotkey,
    /// `whkd`.
    Whkd,
}

impl Program {
    /// The program that a file is for. Scripts have their own ending, and the file for `whkd` usually has none.
    #[must_use]
    pub fn of(path: &Path) -> Self {
        let is_script = path
            .extension()
            .is_some_and(|ending| ending.eq_ignore_ascii_case("ahk"));
        if is_script {
            Self::AutoHotkey
        } else {
            Self::Whkd
        }
    }

    /// Its name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::AutoHotkey => "AutoHotkey",
            Self::Whkd => "whkd",
        }
    }
}

/// A file with hotkeys that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotkeyText {
    /// A script of `AutoHotkey`.
    Script(Script),
    /// A file for `whkd`.
    Whkdrc(Whkdrc),
}

impl HotkeyText {
    /// Reads the content of a file. `layout` says what is on the keys of the keyboard.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when Dapple can't edit the file.
    pub fn from_bytes(
        program: Program,
        content: &[u8],
        layout: &KeyLayout,
    ) -> Result<Self, OpenError> {
        match program {
            Program::AutoHotkey => Script::from_bytes(content).map(Self::Script),
            Program::Whkd => Whkdrc::from_bytes(content, layout).map(Self::Whkdrc),
        }
    }

    /// The text of the file.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Script(script) => script.text(),
            Self::Whkdrc(file) => file.text(),
        }
    }

    /// All hotkeys in the order of the text.
    #[must_use]
    pub fn hotkeys(&self) -> &[Hotkey] {
        match self {
            Self::Script(script) => script.hotkeys(),
            Self::Whkdrc(file) => file.hotkeys(),
        }
    }

    /// The keys of a hotkey exactly as the file writes them.
    #[must_use]
    pub fn keys_as_written(&self, hotkey: &Hotkey) -> &str {
        &self.text()[hotkey.keys_at.clone()]
    }

    /// The hotkeys that belong together, in the order of the text. Each hotkey is in one of them.
    #[must_use]
    pub fn groups(&self) -> &[Group] {
        match self {
            Self::Script(script) => script.groups(),
            Self::Whkdrc(file) => file.groups(),
        }
    }

    /// The lines that the program can't read. A script never has any, as nobody looks for them.
    #[must_use]
    pub fn broken(&self) -> &[BrokenPart] {
        match self {
            Self::Script(_) => &[],
            Self::Whkdrc(file) => file.broken(),
        }
    }

    /// Makes a change and returns the new file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the change isn't possible, or when it would change more than
    /// the one hotkey.
    pub fn apply(&self, edit: &Edit) -> Result<Self, EditError> {
        match self {
            Self::Script(script) => script.apply(edit).map(Self::Script),
            Self::Whkdrc(file) => file.apply(edit).map(Self::Whkdrc),
        }
    }
}

impl From<Script> for HotkeyText {
    fn from(script: Script) -> Self {
        Self::Script(script)
    }
}

impl From<Whkdrc> for HotkeyText {
    fn from(file: Whkdrc) -> Self {
        Self::Whkdrc(file)
    }
}

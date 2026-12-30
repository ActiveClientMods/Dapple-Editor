//! A file for `whkd` and the hotkeys in it.

use std::iter::successors;

use super::broken_part::BrokenPart;
use super::key_layout::KeyLayout;
use super::reader::Reader;
use crate::groups::Group;
use crate::hotkey::{Action, Hotkey};
use crate::keys::Keys;
use crate::open_error::{OpenError, read_utf8};

/// The program that commands are for, as people write it.
const PROGRAMS: [&str; 2] = ["komorebic", "komorebic.exe"];

/// Signs that mean something to a shell, so that a line does more than to run one command.
const SHELL_SIGNS: [char; 11] = [';', '|', '&', '<', '>', '$', '`', '%', '^', '{', '('];

/// A file for `whkd` that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whkdrc {
    /// Its text, exactly as it is on the disk.
    text: String,
    /// What is on the keys of the keyboard.
    layout: KeyLayout,
    /// Its hotkeys in the order of the text.
    hotkeys: Vec<Hotkey>,
    /// The hotkeys that belong together.
    groups: Vec<Group>,
    /// The lines that `whkd` can't read, in the order of the text.
    broken: Vec<BrokenPart>,
    /// The keys that switch all others off and on.
    pause: Option<Keys>,
    /// Whether `PowerShell` runs the commands.
    is_powershell: bool,
    /// Where the line after the last setting starts.
    settings_end: usize,
}

/// A line, with places in the text counted in bytes and without the spaces around it.
#[derive(Debug, Clone, Copy)]
pub struct Line<'text> {
    /// Its text.
    pub text: &'text str,
    /// Where its text starts.
    pub at: usize,
    /// Where the line starts.
    pub start: usize,
    /// Where the next one starts.
    pub next: usize,
}

impl Whkdrc {
    /// Reads the content of a file. `layout` says what is on the keys of the keyboard.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when it isn't UTF-8, or when it doesn't start like a file for `whkd`.
    pub fn from_bytes(content: &[u8], layout: &KeyLayout) -> Result<Self, OpenError> {
        Self::from_text(read_utf8(content)?.to_owned(), layout.clone())
    }

    /// Reads a text.
    pub(super) fn from_text(text: String, layout: KeyLayout) -> Result<Self, OpenError> {
        let read = Reader::new(&text, &layout)
            .read()
            .map_err(|(line, mistake)| OpenError::Whkd {
                line: line + 1,
                mistake,
            })?;
        Ok(Self {
            hotkeys: read.hotkeys,
            groups: read.groups,
            broken: read.broken,
            pause: read.pause,
            is_powershell: read.is_powershell,
            settings_end: read.settings_end,
            text,
            layout,
        })
    }

    /// The text of the file.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// All hotkeys in the order of the text.
    #[must_use]
    pub fn hotkeys(&self) -> &[Hotkey] {
        &self.hotkeys
    }

    /// The hotkeys that belong together, in the order of the text. Each hotkey is in one of them.
    #[must_use]
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// The lines that `whkd` can't read, in the order of the text. They stay as they are until somebody corrects
    /// them.
    #[must_use]
    pub fn broken(&self) -> &[BrokenPart] {
        &self.broken
    }

    /// Where the line after the last setting starts.
    pub(super) fn settings_end(&self) -> usize {
        self.settings_end
    }

    /// What is on the keys of the keyboard.
    pub(super) fn layout(&self) -> &KeyLayout {
        &self.layout
    }

    /// The keys that switch all others off and on.
    pub(super) fn pause(&self) -> Option<&Keys> {
        self.pause.as_ref()
    }

    /// Whether `PowerShell` runs the commands.
    pub(super) fn is_powershell(&self) -> bool {
        self.is_powershell
    }
}

/// Splits a text into its lines.
pub fn lines(text: &str) -> impl Iterator<Item = Line<'_>> {
    let line = move |start: usize| {
        let next = text[start..]
            .find('\n')
            .map_or(text.len(), |end| start + end + 1);
        let all = &text[start..next];
        let at = start + (all.len() - all.trim_start().len());
        (start < text.len()).then_some(Line {
            text: all.trim(),
            at,
            start,
            next,
        })
    };
    successors(line(0), move |last| line(last.next))
}

/// Reads what one line runs.
pub fn read_action(command: &str) -> Action {
    let (program, rest) = command.split_once([' ', '\t']).unwrap_or((command, ""));
    let is_komorebic = PROGRAMS.iter().any(|one| one.eq_ignore_ascii_case(program));
    if is_komorebic && !rest.trim().is_empty() && !rest.contains(SHELL_SIGNS) {
        Action::Command(rest.trim().to_owned())
    } else {
        Action::Code(command.to_owned())
    }
}

/// Reads a comment, or nothing if the text has none. The outer answer is nothing if there is also something else.
pub fn is_only_comment(text: &str) -> Option<Option<String>> {
    let (before, note) = without_comment(text);
    before.trim().is_empty().then_some(note)
}

/// Splits a text before its comment. An empty comment is none.
pub fn without_comment(text: &str) -> (&str, Option<String>) {
    let Some((before, note)) = text.split_once('#') else {
        return (text, None);
    };
    let note = note.trim_start_matches('#').trim();
    (before, (!note.is_empty()).then(|| note.to_owned()))
}

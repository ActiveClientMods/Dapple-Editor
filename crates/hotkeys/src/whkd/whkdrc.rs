//! A file for `whkd` and the hotkeys in it.

use std::iter::successors;
use std::ops::Range;

use super::key_layout::KeyLayout;
use super::mistake::WhkdMistake;
use super::{keys, per_program};
use crate::groups::{Group, Grouping};
use crate::hotkey::{Action, Hotkey};
use crate::keys::Keys;
use crate::open_error::{OpenError, read_utf8};

/// What can run the commands.
const SHELLS: [&str; 3] = ["cmd", "powershell", "pwsh"];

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
    /// The keys that switch all others off and on.
    pause: Option<Keys>,
    /// Whether `PowerShell` runs the commands.
    is_powershell: bool,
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

/// The settings above the hotkeys, which have to be in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Setting {
    /// None was read yet.
    None,
    /// What runs the commands.
    Shell,
    /// The keys that switch all others off.
    Pause,
    /// What runs when somebody presses them.
    Hook,
}

impl Whkdrc {
    /// Reads the content of a file. `layout` says what is on the keys of the keyboard.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when it isn't UTF-8, or when `whkd` would refuse it.
    pub fn from_bytes(content: &[u8], layout: &KeyLayout) -> Result<Self, OpenError> {
        Self::from_text(read_utf8(content)?.to_owned(), layout.clone())
    }

    /// Reads a text.
    pub(super) fn from_text(text: String, layout: KeyLayout) -> Result<Self, OpenError> {
        let mut file = Self {
            text,
            layout,
            hotkeys: Vec::new(),
            groups: Vec::new(),
            pause: None,
            is_powershell: false,
        };
        let mut reader = Reader {
            layout: &file.layout,
            text: &file.text,
            lines: lines(&file.text).collect(),
            setting: Setting::None,
            pause: None,
            is_powershell: false,
            hotkeys: Vec::new(),
        };
        let groups = reader.read().map_err(|(line, mistake)| OpenError::Whkd {
            line: line + 1,
            mistake,
        })?;
        let Reader {
            pause,
            is_powershell,
            hotkeys,
            ..
        } = reader;
        (file.pause, file.is_powershell) = (pause, is_powershell);
        (file.hotkeys, file.groups) = (hotkeys, groups);
        Ok(file)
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

/// A mistake and the line that has it, counted from 0.
type Misplaced = (usize, WhkdMistake);

/// Reads a file from its start to its end.
struct Reader<'text> {
    /// What is on the keys of the keyboard.
    layout: &'text KeyLayout,
    /// The text of the file.
    text: &'text str,
    /// Its lines.
    lines: Vec<Line<'text>>,
    /// The last setting so far.
    setting: Setting,
    /// The keys that switch all others off.
    pause: Option<Keys>,
    /// Whether `PowerShell` runs the commands.
    is_powershell: bool,
    /// The hotkeys so far.
    hotkeys: Vec<Hotkey>,
}

impl Reader<'_> {
    /// Reads all lines and returns the hotkeys that belong together.
    fn read(&mut self) -> Result<Vec<Group>, Misplaced> {
        if self.text.starts_with('\u{feff}') {
            return Err((0, WhkdMistake::Bom));
        }
        let comments = self.lines.iter().filter_map(|line| self.note_in(line));
        let mut grouping = Grouping::new(comments);
        let mut index = 0;
        while let Some(line) = self.lines.get(index).copied() {
            if line.text.is_empty() {
                grouping.blank();
            } else if line.text.starts_with('#') {
                if let Some(note) = self.note_in(&line) {
                    grouping.comment(note);
                }
            } else if line.text.starts_with('.') {
                self.read_setting(line.text)
                    .map_err(|mistake| (index, mistake))?;
                grouping.other_code();
            } else if self.setting == Setting::None {
                return Err((index, WhkdMistake::NoShell));
            } else {
                let mut hotkey = self.read_hotkey(index)?;
                let above = grouping.hotkey(self.hotkeys.len(), None);
                hotkey.note = hotkey.note.or(above);
                index = *hotkey.lines.end();
                self.hotkeys.push(hotkey);
            }
            index += 1;
        }
        if self.setting == Setting::None {
            return Err((0, WhkdMistake::NoShell));
        }
        Ok(grouping.groups)
    }

    /// The text of a line that is only a comment. A hotkey that is switched off says nothing about the others.
    fn note_in<'line>(&self, line: &Line<'line>) -> Option<&'line str> {
        let note = line.text.strip_prefix('#')?;
        let is_hotkey = note
            .split_once([':', '['])
            .is_some_and(|(before, _)| keys::read(before, self.layout).is_ok());
        (!is_hotkey).then_some(note)
    }

    /// Reads a line that starts with a point.
    fn read_setting(&mut self, line: &str) -> Result<(), WhkdMistake> {
        let (name, value) = line.split_once([' ', '\t']).unwrap_or((line, ""));
        let value = without_comment(value).0.trim();
        let setting = match name {
            ".shell" => Setting::Shell,
            ".pause" => Setting::Pause,
            ".pause_hook" => Setting::Hook,
            _ => Setting::None,
        };
        let is_in_place = match setting {
            Setting::None => false,
            Setting::Shell => self.setting == Setting::None,
            Setting::Pause => self.setting == Setting::Shell,
            Setting::Hook => self.setting == Setting::Pause,
        };
        if !is_in_place && self.setting == Setting::None {
            return Err(WhkdMistake::NoShell);
        }
        if !is_in_place || value.is_empty() {
            return Err(WhkdMistake::Setting(line.to_owned()));
        }
        if setting == Setting::Shell && !SHELLS.contains(&value) {
            return Err(WhkdMistake::Shell(value.to_owned()));
        }
        self.is_powershell |= setting == Setting::Shell && value != SHELLS[0];
        if setting == Setting::Pause {
            self.pause = Some(keys::read(value, self.layout)?);
        }
        self.setting = setting;
        Ok(())
    }

    /// Reads the hotkey that starts in the line `first`.
    fn read_hotkey(&self, first: usize) -> Result<Hotkey, Misplaced> {
        let line = self.lines[first];
        let here = |mistake| (first, mistake);
        let end = line.text.find([':', '[']);
        let written = line.text[..end.unwrap_or(line.text.len())].trim_end();
        let keys = keys::read(written, self.layout);
        let keys_at = line.at..line.at + written.len();
        let hotkey = |keys, (action, code_at, note, last): Body| Hotkey {
            keys,
            action,
            condition: None,
            note,
            keys_at,
            code_at,
            lines: first..=last,
        };
        let sign = end.map(|end| (line.at + end, line.text.as_bytes()[end]));
        let body = match sign {
            Some((at, b':')) => self.read_command(at + 1..line.at + line.text.len(), first),
            Some((at, _)) => self.read_block(at, first),
            // The bracket can also be in the next line with something in it
            None => {
                let next = (first + 1..self.lines.len()).find(|&next| {
                    let text = self.lines[next].text;
                    !text.is_empty() && !text.starts_with('#')
                });
                match next.filter(|&next| self.lines[next].text.starts_with('[')) {
                    Some(next) => self.read_block(self.lines[next].at, next),
                    None => return Err(here(WhkdMistake::NoSign)),
                }
            }
        };
        let keys = keys.map_err(here)?;
        body.map(|body| hotkey(keys, body))
    }

    /// Reads the command in a part of the line `index`.
    fn read_command(&self, at: Range<usize>, index: usize) -> Result<Body, Misplaced> {
        let after = &self.text[at.clone()];
        let (command, note) = without_comment(after);
        let start = at.start + (command.len() - command.trim_start().len());
        let command = command.trim();
        if command.is_empty() {
            return Err((index, WhkdMistake::NoCommand));
        }
        let code_at = start..start + command.len();
        Ok((read_action(command), code_at, note, index))
    }

    /// Reads the lines in brackets for several programs. The bracket at `start` is in the line `first`.
    fn read_block(&self, start: usize, first: usize) -> Result<Body, Misplaced> {
        let line = self.lines[first];
        let beside = &self.text[start + 1..line.at + line.text.len()];
        let mut note = is_only_comment(beside).ok_or((first, WhkdMistake::BesideBracket))?;
        let is_end = |index: &usize| self.lines[*index].text.starts_with(']');
        let last = (first + 1..self.lines.len())
            .find(is_end)
            .ok_or((first, WhkdMistake::NotClosed))?;
        for (offset, line) in self.lines[first + 1..last].iter().enumerate() {
            let read = per_program::commands(&[line.text]);
            read.map_err(|mistake| (first + 1 + offset, mistake))?;
        }
        let end = self.lines[last];
        let below = is_only_comment(&end.text[1..]).ok_or((last, WhkdMistake::BesideBracket))?;
        note = note.or(below);
        let inner = &self.text[line.next..end.start];
        let lines = per_program::read(inner).map_err(|mistake| (first, mistake))?;
        Ok((Action::PerProgram(lines), start..end.at + 1, note, last))
    }
}

/// What follows the keys: what they do, where that is, the comment behind it, and the last line.
type Body = (Action, Range<usize>, Option<String>, usize);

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
fn is_only_comment(text: &str) -> Option<Option<String>> {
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

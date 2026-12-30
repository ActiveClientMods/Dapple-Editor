//! Reads a file for `whkd` line by line.

use std::ops::Range;

use super::broken_part::BrokenPart;
use super::key_layout::KeyLayout;
use super::mistake::WhkdMistake;
use super::whkdrc::{Line, is_only_comment, lines, read_action, without_comment};
use super::{keys, per_program};
use crate::groups::{Group, Grouping};
use crate::hotkey::{Action, Hotkey};
use crate::keys::Keys;

/// What can run the commands.
const SHELLS: [&str; 3] = ["cmd", "powershell", "pwsh"];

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

/// A mistake and the line that has it, counted from 0.
type Misplaced = (usize, WhkdMistake);

/// Lines that can't be read.
struct Unreadable {
    /// The last of them.
    last: usize,
    /// The line with the mistake.
    line: usize,
    /// What is wrong.
    mistake: WhkdMistake,
}

impl Unreadable {
    /// A single line.
    fn only(line: usize, mistake: WhkdMistake) -> Self {
        Self {
            last: line,
            line,
            mistake,
        }
    }
}

/// Everything that was found in a file.
pub struct Content {
    /// The hotkeys in the order of the text.
    pub hotkeys: Vec<Hotkey>,
    /// The hotkeys that belong together.
    pub groups: Vec<Group>,
    /// The lines that `whkd` can't read.
    pub broken: Vec<BrokenPart>,
    /// The keys that switch all others off and on.
    pub pause: Option<Keys>,
    /// Whether `PowerShell` runs the commands.
    pub is_powershell: bool,
    /// Where the line after the last setting starts.
    pub settings_end: usize,
}

/// Reads a file from its start to its end.
pub struct Reader<'text> {
    /// What is on the keys of the keyboard.
    layout: &'text KeyLayout,
    /// The text of the file.
    text: &'text str,
    /// Its lines.
    lines: Vec<Line<'text>>,
    /// The last setting so far.
    setting: Setting,
    /// What was found so far.
    content: Content,
}

impl<'text> Reader<'text> {
    /// Starts at the first line.
    pub fn new(text: &'text str, layout: &'text KeyLayout) -> Self {
        Self {
            layout,
            text,
            lines: lines(text).collect(),
            setting: Setting::None,
            content: Content {
                hotkeys: Vec::new(),
                groups: Vec::new(),
                broken: Vec::new(),
                pause: None,
                is_powershell: false,
                settings_end: 0,
            },
        }
    }

    /// Reads all lines. Fails when the file doesn't start like one for `whkd`.
    pub fn read(mut self) -> Result<Content, Misplaced> {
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
            } else if self.setting == Setting::None {
                self.read_shell(line.text)
                    .map_err(|mistake| (index, mistake))?;
                self.content.settings_end = line.next;
                grouping.other_code();
            } else if line.text.starts_with('.') {
                match self.read_setting(line.text) {
                    Ok(()) => self.content.settings_end = line.next,
                    Err(mistake) => self.add_broken(index, Unreadable::only(index, mistake)),
                }
                grouping.other_code();
            } else {
                match self.read_hotkey(index) {
                    Ok(mut hotkey) => {
                        let above = grouping.hotkey(self.content.hotkeys.len(), None);
                        hotkey.note = hotkey.note.or(above);
                        index = *hotkey.lines.end();
                        self.content.hotkeys.push(hotkey);
                    }
                    Err(broken) => {
                        grouping.unreadable();
                        let last = broken.last;
                        self.add_broken(index, broken);
                        index = last;
                    }
                }
            }
            index += 1;
        }
        if self.setting == Setting::None {
            return Err((0, WhkdMistake::NoShell));
        }
        self.content.groups = grouping.groups;
        Ok(self.content)
    }

    /// Remembers lines that can't be read, starting with the line `first`.
    fn add_broken(&mut self, first: usize, broken: Unreadable) {
        let end = self.lines[broken.last];
        let at = self.lines[first].at..end.at + end.text.len();
        let text = self.text[at.clone()].replace("\r\n", "\n");
        let suggestion = match broken.mistake {
            WhkdMistake::TooLate => Some(text.clone()),
            WhkdMistake::Called { .. } => self.with_right_names(&text),
            _ => None,
        };
        self.content.broken.push(BrokenPart {
            text,
            mistake: broken.mistake,
            suggestion,
            line: broken.line + 1,
            lines: first..=broken.last,
            at,
        });
    }

    /// Gives all keys of a hotkey the names that `whkd` has for them. There is no answer if more is wrong.
    fn with_right_names(&self, text: &str) -> Option<String> {
        let (written, rest) = text.split_at(text.find([':', '['])?);
        let right = keys::with_right_names(written.trim_end());
        // The signs behind the keys of several lines stay below each other
        let gap = written.len() - written.trim_end().len();
        let width = if gap > 1 { written.len() } else { 0 };
        let gap = width.saturating_sub(right.len()).max(gap.min(1));
        let text = format!("{right}{}{rest}", " ".repeat(gap));
        let alone = format!(".shell {}\n{text}", SHELLS[0]);
        let content = Reader::new(&alone, self.layout).read().ok()?;
        content.broken.is_empty().then_some(text)
    }

    /// The text of a line that is only a comment. A hotkey that is switched off says nothing about the others.
    fn note_in<'line>(&self, line: &Line<'line>) -> Option<&'line str> {
        let note = line.text.strip_prefix('#')?;
        let is_hotkey = note
            .split_once([':', '['])
            .is_some_and(|(before, _)| keys::read(before, self.layout).is_ok());
        (!is_hotkey).then_some(note)
    }

    /// Reads the first setting, without which `whkd` never starts.
    fn read_shell(&mut self, line: &str) -> Result<(), WhkdMistake> {
        let (name, shell) = name_and_value(line);
        if name != ".shell" || shell.is_empty() {
            return Err(WhkdMistake::NoShell);
        }
        if !SHELLS.contains(&shell) {
            return Err(WhkdMistake::Shell(shell.to_owned()));
        }
        self.content.is_powershell = shell != SHELLS[0];
        self.setting = Setting::Shell;
        Ok(())
    }

    /// Reads a line that starts with a point.
    fn read_setting(&mut self, line: &str) -> Result<(), WhkdMistake> {
        let (name, value) = name_and_value(line);
        let (setting, before) = match name {
            ".pause" => (Setting::Pause, Setting::Shell),
            ".pause_hook" => (Setting::Hook, Setting::Pause),
            _ => return Err(WhkdMistake::Setting(line.to_owned())),
        };
        let is_first = self.content.hotkeys.is_empty() && self.content.broken.is_empty();
        if !is_first || self.setting != before || value.is_empty() {
            return Err(WhkdMistake::Setting(line.to_owned()));
        }
        if setting == Setting::Pause {
            self.content.pause = Some(keys::read(value, self.layout)?);
        }
        self.setting = setting;
        Ok(())
    }

    /// Reads the hotkey that starts in the line `first`.
    fn read_hotkey(&self, first: usize) -> Result<Hotkey, Unreadable> {
        let line = self.lines[first];
        let end = line.text.find([':', '[']);
        let written = line.text[..end.unwrap_or(line.text.len())].trim_end();
        let sign = end.map(|end| (line.at + end, line.text.as_bytes()[end]));
        let body = match sign {
            Some((at, b':')) => self.read_command(at + 1..line.at + line.text.len(), first)?,
            Some((at, _)) => self.read_block(at, first)?,
            // The bracket can also be in the next line with something in it
            None => {
                let next = (first + 1..self.lines.len()).find(|&next| {
                    let text = self.lines[next].text;
                    !text.is_empty() && !text.starts_with('#')
                });
                match next.filter(|&next| self.lines[next].text.starts_with('[')) {
                    Some(next) => self.read_block(self.lines[next].at, next)?,
                    None => return Err(Unreadable::only(first, WhkdMistake::NoSign)),
                }
            }
        };
        let wrong = |mistake| Unreadable {
            last: body.last,
            line: first,
            mistake,
        };
        let keys = keys::read(written, self.layout).map_err(wrong)?;
        let is_block = |action: &Action| matches!(action, Action::PerProgram(_));
        let is_late = !self.content.hotkeys.iter().all(|one| is_block(&one.action));
        if is_block(&body.action) && is_late {
            return Err(wrong(WhkdMistake::TooLate));
        }
        Ok(Hotkey {
            keys,
            action: body.action,
            condition: None,
            note: body.note,
            keys_at: line.at..line.at + written.len(),
            code_at: body.at,
            lines: first..=body.last,
        })
    }

    /// Reads the command in a part of the line `index`.
    fn read_command(&self, at: Range<usize>, index: usize) -> Result<Body, Unreadable> {
        let after = &self.text[at.clone()];
        let (command, note) = without_comment(after);
        let start = at.start + (command.len() - command.trim_start().len());
        let command = command.trim();
        if command.is_empty() {
            return Err(Unreadable::only(index, WhkdMistake::NoCommand));
        }
        Ok(Body {
            action: read_action(command),
            at: start..start + command.len(),
            note,
            last: index,
        })
    }

    /// Reads the lines in brackets for several programs. The bracket at `start` is in the line `first`.
    fn read_block(&self, start: usize, first: usize) -> Result<Body, Unreadable> {
        let line = self.lines[first];
        let beside = &self.text[start + 1..line.at + line.text.len()];
        let before = is_only_comment(beside);
        if before.is_none() && without_comment(beside).0.contains(']') {
            return Err(Unreadable::only(first, WhkdMistake::BesideBracket));
        }
        let last = self.end_of_block(first)?;
        let wrong = |line, mistake| Unreadable {
            last,
            line,
            mistake,
        };
        let above = before.ok_or_else(|| wrong(first, WhkdMistake::BesideBracket))?;
        for (offset, line) in self.lines[first + 1..last].iter().enumerate() {
            let read = per_program::commands(&[line.text]);
            read.map_err(|mistake| wrong(first + 1 + offset, mistake))?;
        }
        let end = self.lines[last];
        let below = is_only_comment(&end.text[1..])
            .ok_or_else(|| wrong(last, WhkdMistake::BesideBracket))?;
        let inner = &self.text[line.next..end.start];
        let lines = per_program::read(inner).map_err(|mistake| wrong(first, mistake))?;
        Ok(Body {
            action: Action::PerProgram(lines),
            at: start..end.at + 1,
            note: above.or(below),
            last,
        })
    }

    /// Finds the line that closes the bracket in the line `first`. Without one, everything up to the next empty
    /// line or the next bracket seems to belong together.
    fn end_of_block(&self, first: usize) -> Result<usize, Unreadable> {
        let is_next = |line: &Line| {
            let code = without_comment(line.text).0.trim_end();
            code.ends_with('[') && !code.contains(':')
        };
        let inside = self.lines[first + 1..].iter();
        let possible = inside.clone().take_while(|line| !is_next(line));
        let end = possible.clone().position(|line| line.text.starts_with(']'));
        end.map(|end| first + 1 + end).ok_or_else(|| {
            let own = possible.take_while(|line| !line.text.is_empty()).count();
            Unreadable {
                last: first + own,
                line: first,
                mistake: WhkdMistake::NotClosed,
            }
        })
    }
}

/// What follows the keys.
struct Body {
    /// What they do.
    action: Action,
    /// Where that is.
    at: Range<usize>,
    /// The comment behind it.
    note: Option<String>,
    /// The last line.
    last: usize,
}

/// Splits a setting, without its comment.
fn name_and_value(line: &str) -> (&str, &str) {
    let (name, value) = line.split_once([' ', '\t']).unwrap_or((line, ""));
    (name, without_comment(value).0.trim())
}

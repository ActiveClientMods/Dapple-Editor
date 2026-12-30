//! A script and the hotkeys in it.

use crate::call;
use crate::groups::{Group, Grouping};
use crate::hotkey::{Action, Hotkey, last_line, next_code, read_keys};
use crate::lines::{Line, LineKind, split};

/// Things that only scripts for version 1 of `AutoHotkey` have.
const OLD: [&str; 8] = [
    "#noenv",
    "#if ",
    "#ifwinactive",
    "#ifwinnotactive",
    "#ifwinexist",
    "#ifwinnotexist",
    "#persistent",
    "#requires autohotkey v1",
];

/// A script that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Script {
    /// Its text, exactly as it is in the file.
    text: String,
    /// Its lines.
    lines: Vec<Line>,
    /// Its hotkeys in the order of the text.
    hotkeys: Vec<Hotkey>,
    /// The hotkeys that belong together.
    groups: Vec<Group>,
    /// The names of its functions that run `komorebic`.
    helpers: Vec<String>,
}

impl Script {
    /// Reads the content of a file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when it isn't UTF-8 or is for an old version of `AutoHotkey`.
    pub fn from_bytes(content: &[u8]) -> Result<Self, OpenError> {
        let text = std::str::from_utf8(content).map_err(|error| {
            let before = &content[..error.valid_up_to()];
            OpenError::NotUtf8 {
                line: before.iter().filter(|byte| **byte == b'\n').count() + 1,
            }
        })?;
        let script = Self::from_text(text.to_owned());
        let old = script.lines.iter().position(|line| {
            let code = script.code(line).to_lowercase();
            line.kind == LineKind::Code && OLD.iter().any(|old| code.starts_with(old))
        });
        match old {
            Some(position) => Err(OpenError::Old { line: position + 1 }),
            None => Ok(script),
        }
    }

    /// Reads a text. There is always an answer, also for a text that is no script.
    #[must_use]
    pub fn from_text(text: String) -> Self {
        let lines = split(&text);
        let mut script = Self {
            text,
            lines,
            hotkeys: Vec::new(),
            groups: Vec::new(),
            helpers: Vec::new(),
        };
        script.helpers = script.find_helpers();
        (script.hotkeys, script.groups) = script.find_hotkeys();
        script
    }

    /// The text of the script.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// All hotkeys in the order of the text. Those that are made while the script runs are missing.
    #[must_use]
    pub fn hotkeys(&self) -> &[Hotkey] {
        &self.hotkeys
    }

    /// The keys of a hotkey exactly as this script writes them.
    #[must_use]
    pub fn keys_as_written(&self, hotkey: &Hotkey) -> &str {
        &self.text[hotkey.keys_at.clone()]
    }

    /// The hotkeys that belong together, in the order of the text. Each hotkey is in one of them.
    #[must_use]
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// The lines of the text.
    pub(crate) fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// The names of the functions that run `komorebic`.
    pub(crate) fn helpers(&self) -> &[String] {
        &self.helpers
    }

    /// Reads what a piece of code does.
    pub(crate) fn read_action(&self, code: &str) -> Action {
        match call::read(code, &self.helpers) {
            Some(call) => Action::Command(call.command),
            None => Action::Code(code.to_owned()),
        }
    }

    /// The code in a line, without a comment.
    fn code(&self, line: &Line) -> &str {
        &self.text[line.text..line.code_end]
    }

    /// Finds the functions that hand their text over to `komorebic`.
    fn find_helpers(&self) -> Vec<String> {
        let mut helpers = Vec::new();
        for (index, line) in self.lines.iter().enumerate() {
            if line.kind != LineKind::Code || line.depth_before > 0 {
                continue;
            }
            let code = self.code(line);
            let Some((name, rest)) = code.split_once('(') else {
                continue;
            };
            let is_name =
                !name.is_empty() && name.chars().all(|one| one.is_alphanumeric() || one == '_');
            let is_arrow = rest.contains("=>");
            let opens_below = || {
                let next = next_code(&self.lines, index + 1);
                next.is_some_and(|next| self.code(&self.lines[next]).starts_with('{'))
            };
            let is_block =
                code.ends_with('{') || (code.ends_with(')') && !is_arrow && opens_below());
            if !is_name || !(is_arrow || is_block) {
                continue;
            }
            let first = if code.ends_with(')') && is_block {
                next_code(&self.lines, index + 1).unwrap_or(index)
            } else {
                index
            };
            let last = last_line(&self.text, &self.lines, first, is_block);
            let body = self.text[line.start..self.lines[last].code_end].to_lowercase();
            if body.contains("komorebic.exe") || body.contains("komorebic ") {
                helpers.push(name.to_owned());
            }
        }
        helpers
    }

    /// Finds the hotkeys and puts them in groups.
    fn find_hotkeys(&self) -> (Vec<Hotkey>, Vec<Group>) {
        let is_outside = |line: &&Line| line.kind == LineKind::Comment && line.depth_before == 0;
        let comments = self.lines.iter().filter(is_outside);
        let mut grouping = Grouping::new(comments.map(|line| &self.text[line.text..line.end]));
        let mut hotkeys = Vec::new();
        let mut condition: Option<String> = None;
        let mut index = 0;
        while let Some(line) = self.lines.get(index) {
            index += 1;
            if line.depth_before > 0 {
                continue;
            }
            match line.kind {
                LineKind::Blank => grouping.blank(),
                LineKind::Comment => grouping.comment(&self.text[line.text..line.end]),
                LineKind::Inside => {}
                LineKind::Code => {
                    let code = self.code(line);
                    if let Some(new) = read_condition(code) {
                        condition = new;
                        grouping.condition();
                    } else if let Some(mut hotkey) = self.read_hotkey(index - 1) {
                        index = hotkey.lines.end() + 1;
                        hotkey.condition.clone_from(&condition);
                        let above = grouping.hotkey(hotkeys.len(), condition.as_ref());
                        hotkey.note = hotkey.note.or(above);
                        hotkeys.push(hotkey);
                    } else {
                        grouping.other_code();
                    }
                }
            }
        }
        (hotkeys, grouping.groups)
    }

    /// Reads the hotkey that starts in a line, but not its condition.
    fn read_hotkey(&self, first: usize) -> Option<Hotkey> {
        let line = &self.lines[first];
        let (keys, keys_at) = read_keys(&self.text, line)?;
        let sign_end = keys_at.end + 2;
        let after = &self.text[sign_end..line.code_end];
        let own_start = sign_end + (after.len() - after.trim_start().len());
        let comment = self.text[line.code_end..line.end]
            .trim()
            .trim_start_matches(';')
            .trim();

        let start = if own_start < line.code_end {
            Some((first, own_start))
        } else {
            next_code(&self.lines, first + 1).map(|next| (next, self.lines[next].text))
        };
        let (action, code_at, last) = match start {
            Some((next, _))
                if next != first && read_keys(&self.text, &self.lines[next]).is_some() =>
            {
                (Action::LikeNext, sign_end..sign_end, first)
            }
            Some((next, start)) if next == first || self.text[start..].starts_with('{') => {
                let is_block = self.text[start..].starts_with('{');
                let last = last_line(&self.text, &self.lines, next, is_block);
                let code_at = start..self.lines[last].code_end.max(start);
                (self.read_action(&self.text[code_at.clone()]), code_at, last)
            }
            _ => (Action::Function, sign_end..sign_end, first),
        };
        Some(Hotkey {
            keys,
            action,
            condition: None,
            note: (!comment.is_empty()).then(|| comment.to_owned()),
            keys_at,
            code_at,
            lines: first..=last,
        })
    }
}

/// Reads the line that starts or ends a condition for the hotkeys below it.
pub fn read_condition(code: &str) -> Option<Option<String>> {
    const NAME: &str = "#hotif";
    let begin = code.get(..NAME.len())?;
    let rest = &code[NAME.len()..];
    let is_it =
        begin.eq_ignore_ascii_case(NAME) && (rest.is_empty() || rest.starts_with([' ', '\t']));
    let rest = rest.trim();
    is_it.then(|| (!rest.is_empty()).then(|| rest.to_owned()))
}

/// Why the hotkeys of a file can't be edited.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OpenError {
    /// The text has another encoding.
    #[error(
        "The script is not saved as UTF-8. Save it with that encoding in a text editor and open it again."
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
}

impl OpenError {
    /// The line with the reason, counted from 1.
    #[must_use]
    pub fn line(&self) -> usize {
        match self {
            Self::NotUtf8 { line } | Self::Old { line } => *line,
        }
    }
}

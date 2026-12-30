//! A hotkey in a script, and how to find them.

use std::ops::{Range, RangeInclusive};

use crate::keys::Keys;
use crate::lines::{Line, LineKind};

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
}

/// A hotkey with its places in the script, counted in bytes.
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
    /// Where its code is. It is empty if it has none.
    pub(crate) code_at: Range<usize>,
    /// The first and the last of its lines.
    pub(crate) lines: RangeInclusive<usize>,
}

impl Hotkey {
    /// Where the sign between its keys and its code ends.
    pub(crate) fn sign_end(&self) -> usize {
        self.keys_at.end + 2
    }
}

/// The keys at the start of a line, and where they are. Nothing means that the line is no hotkey.
pub fn read_keys(text: &str, line: &Line) -> Option<(Keys, Range<usize>)> {
    if line.kind != LineKind::Code || line.depth_before > 0 {
        return None;
    }
    let code = &text[line.text..line.code_end];
    let end = code.find("::")?;
    let written = &code[..end];
    if written.is_empty() || written.starts_with(':') || written.ends_with([' ', '\t']) {
        return None;
    }
    let keys = Keys::from_script(written)?;
    Some((keys, line.text..line.text + end))
}

/// Whether a line replaces words while somebody writes.
fn is_hotstring(code: &str) -> bool {
    code.strip_prefix(':')
        .is_some_and(|rest| rest.contains("::"))
}

/// Finds the last line of the code that starts in line `first`. It goes on while brackets are open. Without a
/// block, it also goes on when the end of a line or the start of the next one says so.
pub fn last_line(text: &str, lines: &[Line], first: usize, is_block: bool) -> usize {
    let depth = lines[first].depth_before;
    let mut last = last_inside(lines, first);
    while let Some(next) = next_code(lines, last + 1) {
        let is_open = lines[last].depth_after > depth;
        if !is_open && (is_block || !goes_on(text, &lines[last], &lines[next])) {
            break;
        }
        last = last_inside(lines, next);
    }
    last
}

/// The last line of a text in brackets that follows the line `index`.
fn last_inside(lines: &[Line], index: usize) -> usize {
    let is_code = |line: &&Line| line.kind == LineKind::Inside && line.code_end > line.text;
    let following = lines[index + 1..]
        .iter()
        .take_while(|line| line.kind == LineKind::Inside);
    let last = following
        .enumerate()
        .filter(|(_, line)| is_code(line))
        .last();
    last.map_or(index, |(offset, _)| index + 1 + offset)
}

/// The next line with code.
pub fn next_code(lines: &[Line], from: usize) -> Option<usize> {
    let rest = lines.get(from..)?;
    rest.iter()
        .position(|line| line.kind == LineKind::Code)
        .map(|found| from + found)
}

/// Whether two lines are one piece of code.
fn goes_on(text: &str, line: &Line, next: &Line) -> bool {
    let code = |line: &Line| &text[line.text..line.code_end];
    let (before, after) = (code(line), code(next));
    if read_keys(text, next).is_some() || is_hotstring(after) || after.starts_with('#') {
        return false;
    }
    let ends_open = before.ends_with([',', '+', '-', '*', '/', '.', '=', '&', '|', '<', '>', '?', ':', '^', '~'])
        && !before.ends_with("++")
        && !before.ends_with("--")
        // The sign of a hotkey
        && !before.ends_with("::");
    let starts_open = after.starts_with([
        ',', '+', '-', '*', '/', '.', '=', '&', '|', '<', '>', '?', ':', '^', '~',
    ]) && !after.starts_with("++")
        && !after.starts_with("--");
    let word = after
        .split([' ', '\t'])
        .next()
        .unwrap_or_default()
        .to_lowercase();
    ends_open || starts_open || matches!(word.as_str(), "and" | "or" | "is" | "in")
}

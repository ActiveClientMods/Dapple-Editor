//! The lines of a script, and what `AutoHotkey` sees in each.
//!
//! This only knows as much of the language as it takes to say which lines are code, where a comment starts
//! and which brackets are open. A line that belongs to a longer text or comment is never read as code.

/// What a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// Nothing is in it.
    Blank,
    /// It is a comment from its start to its end.
    Comment,
    /// `AutoHotkey` runs it, or it says something about the script.
    Code,
    /// It is in the middle of a longer comment or text.
    Inside,
}

/// A line with places in the script, counted in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// What it is.
    pub kind: LineKind,
    /// Where it starts.
    pub start: usize,
    /// Where the next one starts.
    pub next: usize,
    /// Where its first character is that is no space.
    pub text: usize,
    /// Where its code ends, without the spaces after it. The same as `text` if it has none.
    pub code_end: usize,
    /// Where its text ends, with a comment but without the line ending.
    pub end: usize,
    /// How many brackets are open before it.
    pub depth_before: usize,
    /// How many brackets are open after it.
    pub depth_after: usize,
}

/// What is still open at the end of a line.
#[derive(Default)]
struct Open {
    /// How many brackets.
    depth: usize,
    /// The quote of a text that isn't closed. The next line can go on with it in brackets.
    quote: Option<char>,
    /// Whether a long comment goes on.
    is_comment: bool,
    /// Whether lines between brackets go on, as a part of the line before.
    is_section: bool,
}

/// Splits a script into its lines.
pub fn split(text: &str) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut open = Open::default();
    let mut start = 0;
    while start < text.len() {
        let next = text[start..]
            .find('\n')
            .map_or(text.len(), |found| start + found + 1);
        let has_code_before = lines.iter().rev().any(|line| line.kind == LineKind::Code);
        lines.push(read(text, start, next, &mut open, has_code_before));
        start = next;
    }
    lines
}

/// Reads one line, and remembers what it leaves open.
fn read(text: &str, start: usize, next: usize, open: &mut Open, has_code_before: bool) -> Line {
    let whole = text[start..next].trim_end_matches(['\n', '\r']);
    let end = start + whole.len();
    let content = whole.trim_matches([' ', '\t', '\u{feff}']);
    let first = start + (whole.len() - whole.trim_start_matches([' ', '\t', '\u{feff}']).len());
    let depth_before = open.depth;
    let line = |kind, text, code_end, depth_after| Line {
        kind,
        start,
        next,
        text,
        code_end,
        end,
        depth_before,
        depth_after,
    };

    if open.is_comment || content.starts_with("/*") {
        // The end is only seen at the start or the end of a line. What follows it at the start is code
        if let Some(rest) = content.strip_prefix("*/").filter(|_| open.is_comment) {
            open.is_comment = false;
            let rest_start = first + 2 + (rest.len() - rest.trim_start().len());
            let code_end = scan(text, rest_start, end, open);
            let kind = if code_end > rest_start {
                LineKind::Code
            } else {
                LineKind::Comment
            };
            return line(kind, rest_start, code_end, open.depth);
        }
        open.is_comment = !(content.len() > 3 && content.ends_with("*/")
            || open.is_comment && content.ends_with("*/"));
        return line(LineKind::Inside, first, first, depth_before);
    }
    if open.is_section {
        if content.starts_with(')') {
            open.is_section = false;
            let code_end = scan(text, first + 1, end, open);
            return line(LineKind::Inside, first, code_end, open.depth);
        }
        return line(LineKind::Inside, first, first, depth_before);
    }
    if content.is_empty() {
        return line(LineKind::Blank, first, first, depth_before);
    }
    if content.starts_with(';') {
        return line(LineKind::Comment, first, first, depth_before);
    }
    if content.starts_with('(') && !content.contains(')') && has_code_before {
        open.is_section = true;
        return line(LineKind::Inside, first, first, depth_before);
    }
    // A text can't go on in the next line in any other way
    open.quote = None;
    let code_end = if has_free_text(content) {
        end_of_code(text, first, end)
    } else {
        scan(text, first, end, open)
    };
    line(LineKind::Code, first, code_end, open.depth)
}

/// Whether a line replaces a word by a text that isn't code. Quotes and brackets in it mean nothing.
fn has_free_text(content: &str) -> bool {
    let Some((options, rest)) = content
        .strip_prefix(':')
        .and_then(|rest| rest.split_once(':'))
    else {
        return false;
    };
    let is_code = options.to_lowercase().contains('x');
    let opens = rest
        .split_once("::")
        .is_some_and(|(_, after)| after.trim_start().starts_with('{'));
    !is_code && !opens
}

/// Where the code ends if nothing in it matters.
fn end_of_code(text: &str, from: usize, end: usize) -> usize {
    let mut open = Open::default();
    scan(text, from, end, &mut open)
}

/// Goes through code, counts its brackets and returns where it ends.
fn scan(text: &str, from: usize, end: usize, open: &mut Open) -> usize {
    let mut is_escaped = false;
    let mut before = ' ';
    let mut code_end = from;
    for (offset, character) in text[from..end].char_indices() {
        let is_space = matches!(before, ' ' | '\t');
        // A comment also starts inside of a text
        if character == ';' && is_space && !is_escaped {
            break;
        }
        if !matches!(character, ' ' | '\t') {
            code_end = from + offset + character.len_utf8();
        }
        before = character;
        if is_escaped {
            is_escaped = false;
            continue;
        }
        match (open.quote, character) {
            (_, '`') => is_escaped = true,
            (Some(quote), _) if quote == character => open.quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => open.quote = Some(character),
            (None, '(' | '[' | '{') => open.depth += 1,
            (None, ')' | ']' | '}') => open.depth = open.depth.saturating_sub(1),
            _ => {}
        }
    }
    code_end
}

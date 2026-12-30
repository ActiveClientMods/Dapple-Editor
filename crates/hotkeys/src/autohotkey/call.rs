//! Commands of `komorebic` in the code of a hotkey.

use std::ops::Range;

/// The names of the program in a command line.
const PROGRAMS: [&str; 2] = ["komorebic.exe ", "komorebic "];

/// A command in a piece of code.
#[derive(Debug, PartialEq, Eq)]
pub struct Call {
    /// The command without the name of the program.
    pub command: String,
    /// Where the command is in the code, inside of the quotes.
    pub at: Range<usize>,
    /// The quote around it.
    pub quote: char,
}

/// Reads code that does nothing but run one command, either with `Run` or with one of the functions of the
/// script that are named in `helpers`.
pub fn read(code: &str, helpers: &[String]) -> Option<Call> {
    let name_end = code.find(|one: char| !one.is_alphanumeric() && one != '_')?;
    let (name, rest) = code.split_at(name_end);
    let is_helper = helpers.iter().any(|one| one.eq_ignore_ascii_case(name));
    let is_run = ["run", "runwait"]
        .iter()
        .any(|one| one.eq_ignore_ascii_case(name));
    if !is_helper && !is_run {
        return None;
    }

    let has_brackets = rest.starts_with('(');
    let rest = rest
        .strip_prefix('(')
        .unwrap_or(rest)
        .trim_start_matches([' ', '\t']);
    let quote = rest
        .chars()
        .next()
        .filter(|one| matches!(one, '"' | '\''))?;
    let start = code.len() - rest.len() + 1;
    let (value, length) = read_text(&code[start..], quote)?;
    let after = code[start + length + 1..].trim();
    let others = if has_brackets {
        after.strip_suffix(')')?
    } else {
        after
    };
    // More than the call, or a text that is put together from pieces
    if others.contains(['(', ')', '{', '\n']) || !(others.is_empty() || others.starts_with(',')) {
        return None;
    }
    if is_helper {
        return others.is_empty().then_some(Call {
            command: value,
            at: start..start + length,
            quote,
        });
    }
    let program = PROGRAMS.iter().find(|one| {
        value
            .get(..one.len())
            .is_some_and(|begin| begin.eq_ignore_ascii_case(one))
    })?;
    Some(Call {
        command: value[program.len()..].trim_start().to_owned(),
        at: start + program.len()..start + length,
        quote,
    })
}

/// Reads a text up to its quote. Returns it without escape signs, and its length in the code.
fn read_text(code: &str, quote: char) -> Option<(String, usize)> {
    let mut value = String::new();
    let mut characters = code.char_indices();
    while let Some((offset, character)) = characters.next() {
        match character {
            '`' => match characters.next()?.1 {
                escaped @ ('`' | '"' | '\'' | ';') => value.push(escaped),
                // A line break or something else that can't be in a command
                _ => return None,
            },
            _ if character == quote => return Some((value, offset)),
            _ => value.push(character),
        }
    }
    None
}

/// Writes a command so that it can stand between two quotes.
pub fn escape(command: &str, quote: char) -> String {
    let mut text = String::new();
    for character in command.chars() {
        if character == '`' || character == quote || character == ';' {
            text.push('`');
        }
        text.push(character);
    }
    text
}

/// Writes code that runs a command, with the function `helper` of the script if it has one.
pub fn write(command: &str, helper: Option<&String>) -> String {
    let command = escape(command, '"');
    match helper {
        Some(name) => format!("{name}(\"{command}\")"),
        None => format!("Run(\"komorebic.exe {command}\", , \"Hide\")"),
    }
}

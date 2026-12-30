//! What a hotkey does in each program, for example `notepad : komorebic close` in one line.

use super::mistake::WhkdMistake;
use super::whkdrc::without_comment;

/// Reads the lines between the brackets. The result has no space at the start and the end of each line, and no
/// empty lines around all.
pub fn read(inner: &str) -> Result<String, WhkdMistake> {
    let lines: Vec<&str> = inner.lines().map(str::trim).collect();
    if commands(&lines)?.is_empty() {
        return Err(WhkdMistake::NoProgram);
    }
    Ok(lines.join("\n").trim_matches('\n').to_owned())
}

/// The commands in the lines, without their comments.
pub fn commands<'text>(lines: &[&'text str]) -> Result<Vec<&'text str>, WhkdMistake> {
    let is_one = |line: &&&str| !line.is_empty() && !line.starts_with('#');
    lines.iter().filter(is_one).copied().map(command).collect()
}

/// The command in a line.
fn command(line: &str) -> Result<&str, WhkdMistake> {
    let wrong = || WhkdMistake::ProgramLine(line.to_owned());
    let (program, command) = without_comment(line).0.split_once(':').ok_or_else(wrong)?;
    let (program, command) = (program.trim(), command.trim());
    if program.is_empty() || command.is_empty() {
        Err(wrong())
    } else if is_name(program) {
        Ok(command)
    } else {
        Err(WhkdMistake::ProgramName(program.to_owned()))
    }
}

/// Writes the lines with brackets around them. `indent` stands before the line with the keys.
pub fn write(lines: &str, indent: &str, ending: &str) -> String {
    let mut text = format!("[{ending}");
    for line in lines.lines() {
        if !line.is_empty() {
            text.push_str(indent);
            text.push_str("    ");
            text.push_str(line);
        }
        text.push_str(ending);
    }
    text.push_str(indent);
    text.push(']');
    text
}

/// Whether `whkd` accepts this as the name of a program. With any other one it refuses the whole file.
fn is_name(program: &str) -> bool {
    let is_letter = |one: char| one.is_ascii_alphabetic() || one == '_';
    let is_possible = |word: &str| {
        word.chars()
            .all(|one| is_letter(one) || one.is_ascii_digit())
    };
    let words: Vec<&str> = program.split_whitespace().collect();
    words.iter().all(|word| is_possible(word))
        && match words[..] {
            [only] => only.contains(is_letter),
            _ => words.iter().all(|word| word.starts_with(is_letter)),
        }
}

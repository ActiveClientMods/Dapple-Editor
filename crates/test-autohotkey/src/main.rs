//! Stands in for `AutoHotkey` while Dapple is developed and tested. It never runs a script. It only answers whether
//! one has a mistake.

use std::env;
use std::fs;
use std::process::ExitCode;

/// A text that makes it refuse a script.
const REFUSED: &str = "AutoHotkey refuses this";

/// Reads the script behind `/validate` and refuses it if it holds [`REFUSED`]. Everything else is a mistake of
/// Dapple.
fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let is_check = arguments.iter().any(|argument| argument == "/validate");
    let Some(script) = arguments.last().filter(|_| is_check) else {
        return ExitCode::from(101);
    };
    let Ok(content) = fs::read_to_string(script) else {
        return ExitCode::from(101);
    };
    let Some(line) = content.lines().position(|line| line.contains(REFUSED)) else {
        return ExitCode::SUCCESS;
    };
    println!(
        "{} ({}) : ==> An invented reason",
        script.display(),
        line + 1
    );
    ExitCode::from(2)
}

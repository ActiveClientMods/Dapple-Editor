//! Stands in for `komorebic` while Dapple is developed and tested, so nothing talks to a real
//! komorebi. It answers in the same form, and its answers are invented.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

/// An invented schema. The one of komorebi must not be part of this repository.
const SCHEMA: &str = include_str!("../../../tests/fixtures/schema.json");

/// An invented state with two monitors, and titles that must never leave the Rust part.
const STATE: &str = include_str!("../../../tests/fixtures/state.json");

/// A text that makes `check` refuse a file.
const REFUSED: &str = "komorebi refuses this";

/// The commands that would change something. Here they only end well.
const CHANGING: [&str; 16] = [
    "border",
    "border-colour",
    "border-implementation",
    "border-offset",
    "border-style",
    "border-width",
    "container-padding",
    "global-work-area-offset",
    "monitor-work-area-offset",
    "stackbar-mode",
    "transparency",
    "transparency-alpha",
    "workspace-layout",
    "workspace-name",
    "workspace-padding",
    "workspace-work-area-offset",
];

/// Answers one command.
fn main() -> ExitCode {
    match env::args().nth(1).as_deref() {
        Some("configuration") => configuration(),
        Some("static-config-schema") => {
            println!("{SCHEMA}");
            ExitCode::SUCCESS
        }
        Some("--version") => {
            println!("komorebic 0.1.41\ntag:invented");
            ExitCode::SUCCESS
        }
        Some("check") => check(),
        // It pretends that komorebi runs
        Some("state") => {
            println!("{STATE}");
            ExitCode::SUCCESS
        }
        Some(name) if CHANGING.contains(&name) => ExitCode::SUCCESS,
        _ => ExitCode::from(2),
    }
}

/// Reads the file behind `--komorebi-config` and refuses it if it holds [`REFUSED`].
fn check() -> ExitCode {
    let file = env::args_os().nth(3);
    match file.map(fs::read_to_string) {
        Some(Ok(content)) if !content.contains(REFUSED) => ExitCode::SUCCESS,
        _ => {
            eprintln!("Error: an invented reason at line 1 column 1\n\nLocation:\n    nowhere");
            ExitCode::FAILURE
        }
    }
}

/// Prints the path of the settings file, or nothing if there is none.
///
/// It fails without `KOMOREBI_CONFIG_HOME`. The real program would look into the folder of the user,
/// where a real settings file could be.
fn configuration() -> ExitCode {
    let Some(folder) = env::var_os("KOMOREBI_CONFIG_HOME").map(PathBuf::from) else {
        return ExitCode::from(101);
    };
    if !folder.is_dir() {
        return ExitCode::from(101);
    }
    let file = folder.join("komorebi.json");
    if file.is_file() {
        println!("{}", file.display());
    }
    ExitCode::SUCCESS
}

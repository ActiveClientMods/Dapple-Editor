//! Stands in for `komorebic` while Dapple is developed and tested, so nothing talks to a real
//! komorebi. It answers in the same form, and its answers are invented.

use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

/// An invented schema. The one of komorebi must not be part of this repository.
const SCHEMA: &str = include_str!("../../../tests/fixtures/schema.json");

/// An invented state with two monitors, and titles that must never leave the Rust part.
const STATE: &str = include_str!("../../../tests/fixtures/state.json");

/// Invented settings that the invented komorebi uses.
const GLOBAL_STATE: &str = include_str!("../../../tests/fixtures/global-state.json");

/// The variable with a file for the commands that would change something. Tests read it.
const SENT: &str = "DAPPLE_SENT_COMMANDS";

/// A text that makes `check` refuse a file.
const REFUSED: &str = "komorebi refuses this";

/// The commands that would change something. Here they are only written down.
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
        Some("global-state") => {
            println!("{GLOBAL_STATE}");
            ExitCode::SUCCESS
        }
        Some(name) if CHANGING.contains(&name) => write_down(),
        _ => ExitCode::from(2),
    }
}

/// Adds this command to the file for tests, if there is one.
fn write_down() -> ExitCode {
    let Some(path) = env::var_os(SENT) else {
        return ExitCode::SUCCESS;
    };
    let line: Vec<String> = env::args().skip(1).collect();
    let file = fs::OpenOptions::new().create(true).append(true).open(path);
    match file.and_then(|mut file| writeln!(file, "{}", line.join(" "))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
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

//! Stands in for `komorebic` while Dapple is developed and tested, so nothing talks to a real
//! komorebi. It answers in the same form, and its answers are invented.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

/// An invented schema. The one of komorebi must not be part of this repository.
const SCHEMA: &str = include_str!("../../../tests/fixtures/schema.json");

/// Answers one command.
fn main() -> ExitCode {
    match env::args().nth(1).as_deref() {
        Some("configuration") => configuration(),
        Some("static-config-schema") => {
            println!("{SCHEMA}");
            ExitCode::SUCCESS
        }
        _ => ExitCode::from(2),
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

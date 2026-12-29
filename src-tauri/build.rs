//! Prepares the resources and permissions that Tauri needs at compile time.

use tauri_build::{AppManifest, Attributes};

/// The commands that the window can call. Each also needs a permission in `capabilities`.
const COMMANDS: &[&str] = &[
    "choose_settings",
    "describe_settings",
    "edit_settings",
    "find_settings",
    "open_in_editor",
    "open_log",
    "read_settings_again",
    "redo_edit",
    "undo_edit",
    "write_log",
];

/// Runs the build step of Tauri.
///
/// # Errors
///
/// Fails when the settings of the app are wrong.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(Attributes::new().app_manifest(manifest))?;
    Ok(())
}

//! Prepares the resources and permissions that Tauri needs at compile time.

use tauri_build::{AppManifest, Attributes};

/// The commands that the window can call. Each also needs a permission in `capabilities`.
const COMMANDS: &[&str] = &[
    "change_preferences",
    "check_settings",
    "choose_hotkeys",
    "choose_settings",
    "compare_hotkeys_with_disk",
    "compare_with_backup",
    "compare_with_disk",
    "compare_with_hotkey_backup",
    "compare_with_profile",
    "delete_backups",
    "delete_hotkey_backups",
    "delete_profile",
    "describe_command",
    "describe_dapple",
    "describe_desktop",
    "describe_settings",
    "edit_hotkeys",
    "edit_settings",
    "find_hotkeys",
    "find_settings",
    "list_backups",
    "list_commands",
    "list_hotkey_backups",
    "list_profiles",
    "list_windows",
    "open_in_editor",
    "open_log",
    "open_profile_folder",
    "read_hotkeys_again",
    "read_settings_again",
    "reapply_changes",
    "reapply_hotkeys",
    "record_keys",
    "redo_edit",
    "redo_hotkeys",
    "rename_profile",
    "restore_backup",
    "restore_hotkey_backup",
    "review_hotkeys",
    "review_settings",
    "save_as_profile",
    "save_hotkeys",
    "save_settings",
    "show_changes",
    "show_hotkeys_in_folder",
    "stop_recording",
    "undo_edit",
    "undo_hotkeys",
    "update_profile",
    "use_profile",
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

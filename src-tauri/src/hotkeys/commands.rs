//! What the window can do with the file that has the hotkeys.
//!
//! The window never names a path. It can only open the file that Dapple finds, or the one that the user
//! chose in the dialog of Windows.

use hotkeys::Program;
use komorebi::{ArgumentInfo, CommandInfo};
use tauri::{State, Window};
use tauri_plugin_dialog::DialogExt;
use tracing::error;

use super::Hotkeys;
use super::hotkey_edit::HotkeyEdit;
use super::hotkey_file::HotkeyFile;
use crate::files::comparison::ComparedLine;
use crate::files::{EarlierVersion, FileOnDisk, Reapplied, SaveOutcome};
use crate::question::ask;
use crate::unsaved::may_go_on;

/// Opens the file with the hotkeys for komorebi, or answers with nothing if nobody finds one.
///
/// # Errors
///
/// Fails with a sentence for the user when the file can't be read.
#[tauri::command(async)]
pub fn find_hotkeys(hotkeys: State<'_, Hotkeys>) -> Result<Option<HotkeyFile>, String> {
    hotkeys.find()
}

/// Lets the user choose a file and opens it. Dapple opens it again after the next start. The answer is nothing
/// when they choose none, or when they want to keep changes that are not saved yet.
///
/// # Errors
///
/// Fails with a sentence for the user when the file can't be read.
#[tauri::command(async)]
pub fn choose_hotkeys(
    window: Window,
    hotkeys: State<'_, Hotkeys>,
) -> Result<Option<HotkeyFile>, String> {
    if !may_go_on(&window, hotkeys.has_changes()) {
        return Ok(None);
    }
    let mut dialog = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Choose the file with your hotkeys");
    // The dialog starts with the first of them. A file for whkd usually has no ending
    let mut filters = [
        ("AutoHotkey scripts (*.ahk)", "ahk"),
        ("All files, also whkdrc", "*"),
    ];
    if let Ok(open) = hotkeys.path() {
        if Program::of(&open) == Program::Whkd {
            filters.reverse();
        }
        if let Some(folder) = open.parent() {
            dialog = dialog.set_directory(folder);
        }
    }
    for (name, ending) in filters {
        dialog = dialog.add_filter(name, &[ending]);
    }
    let Some(chosen) = dialog.blocking_pick_file() else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|cause| {
        error!(%cause, "The dialog chose something that is no file");
        "This can't be opened. Choose a file on this computer.".to_owned()
    })?;
    let file = hotkeys.open(&path)?;
    hotkeys.preferences.remember_script(&path);
    Ok(Some(file))
}

/// Reads the open file again. Its changes are gone then, so the user is asked first, unless they have already
/// decided. The answer is nothing when they keep the changes.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or it can't be read.
#[tauri::command(async)]
pub fn read_hotkeys_again(
    window: Window,
    hotkeys: State<'_, Hotkeys>,
    drops_changes: bool,
) -> Result<Option<HotkeyFile>, String> {
    if !drops_changes && !may_go_on(&window, hotkeys.has_changes()) {
        return Ok(None);
    }
    hotkeys.open(&hotkeys.path()?).map(Some)
}

/// Shows the file in its folder. Opening a script would run it.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or Windows can't show it.
#[tauri::command(async)]
pub fn show_hotkeys_in_folder(hotkeys: State<'_, Hotkeys>) -> Result<(), String> {
    let path = hotkeys.path()?;
    tauri_plugin_opener::reveal_item_in_dir(&path).map_err(|cause| {
        error!(%cause, "Could not show the hotkeys in their folder");
        format!(
            "Windows can't show the folder. Your file is \"{}\".",
            path.display()
        )
    })
}

/// Changes one hotkey. Nothing is saved yet.
///
/// # Errors
///
/// Fails with a sentence for the user when the change can't be made.
#[tauri::command(async)]
pub fn edit_hotkeys(hotkeys: State<'_, Hotkeys>, edit: HotkeyEdit) -> Result<HotkeyFile, String> {
    hotkeys.edit(edit)
}

/// Takes the last change back.
///
/// # Errors
///
/// Fails with a sentence for the user when no file can be edited.
#[tauri::command(async)]
pub fn undo_hotkeys(hotkeys: State<'_, Hotkeys>) -> Result<HotkeyFile, String> {
    hotkeys.change(|draft| {
        draft.undo();
        Ok(())
    })
}

/// Brings the last undone change back.
///
/// # Errors
///
/// Fails with a sentence for the user when no file can be edited.
#[tauri::command(async)]
pub fn redo_hotkeys(hotkeys: State<'_, Hotkeys>) -> Result<HotkeyFile, String> {
    hotkeys.change(|draft| {
        draft.redo();
        Ok(())
    })
}

/// Shows which lines saving would change.
///
/// # Errors
///
/// Fails with a sentence for the user when nothing can be edited.
#[tauri::command(async)]
pub fn review_hotkeys(hotkeys: State<'_, Hotkeys>) -> Result<Vec<Vec<ComparedLine>>, String> {
    hotkeys.review()
}

/// Saves all changes and lets a running file use them.
///
/// # Errors
///
/// Fails with a sentence for the user that says what happened to the file.
#[tauri::command(async)]
pub fn save_hotkeys(hotkeys: State<'_, Hotkeys>) -> Result<SaveOutcome<HotkeyFile>, String> {
    hotkeys.save()
}

/// Looks whether somebody else changed the open file.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or it can't be read.
#[tauri::command(async)]
pub fn compare_hotkeys_with_disk(hotkeys: State<'_, Hotkeys>) -> Result<FileOnDisk, String> {
    hotkeys.compare_with_disk()
}

/// Reads the open file again and makes the changes in it once more, as far as they fit.
///
/// # Errors
///
/// Fails with a sentence for the user when that isn't possible. The changes are then as before.
#[tauri::command(async)]
pub fn reapply_hotkeys(
    hotkeys: State<'_, Hotkeys>,
) -> Result<Reapplied<HotkeyFile, String>, String> {
    hotkeys.reapply()
}

/// Lists the earlier versions of the open file, the newest one first.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or the list can't be read.
#[tauri::command(async)]
pub fn list_hotkey_backups(hotkeys: State<'_, Hotkeys>) -> Result<Vec<EarlierVersion>, String> {
    hotkeys.versions()?.list()
}

/// Shows which lines change when an earlier version is restored.
///
/// # Errors
///
/// Fails with a sentence for the user when the version can't be read.
#[tauri::command(async)]
pub fn compare_with_hotkey_backup(
    hotkeys: State<'_, Hotkeys>,
    id: u64,
) -> Result<Vec<Vec<ComparedLine>>, String> {
    hotkeys.compare_with_backup(id)
}

/// Deletes one earlier version of the open file for good, or all of them without an `id`. It asks first. The
/// answer is whether the user agreed.
///
/// # Errors
///
/// Fails with a sentence for the user when a version can't be deleted.
#[tauri::command(async)]
pub fn delete_hotkey_backups(
    window: Window,
    hotkeys: State<'_, Hotkeys>,
    id: Option<u64>,
) -> Result<bool, String> {
    let text = match id {
        Some(_) => "Delete this backup? It can't be brought back.",
        None => {
            "Delete all backups of this file, also the first one? They can't be brought back. \
             Your hotkeys stay as they are."
        }
    };
    if !ask(&window, text, "Delete", "Cancel").blocking_show() {
        return Ok(false);
    }
    hotkeys.versions()?.delete(id).map(|()| true)
}

/// Replaces the file by an earlier version. The answer is nothing when the user wants to keep changes that are
/// not saved yet.
///
/// # Errors
///
/// Fails with a sentence for the user that says what happened to the file.
#[tauri::command(async)]
pub fn restore_hotkey_backup(
    window: Window,
    hotkeys: State<'_, Hotkeys>,
    id: u64,
) -> Result<Option<SaveOutcome<HotkeyFile>>, String> {
    if !may_go_on(&window, hotkeys.has_changes()) {
        return Ok(None);
    }
    hotkeys.restore(id).map(Some)
}

/// Waits until the user presses keys, and returns them as people read them. The answer is nothing when they press
/// none.
///
/// # Errors
///
/// Fails with a sentence for the user when Windows doesn't allow it.
#[tauri::command(async)]
pub fn record_keys(hotkeys: State<'_, Hotkeys>) -> Result<Option<String>, String> {
    hotkeys.record_keys()
}

/// Ends the waiting for keys. Does nothing if there is none.
#[tauri::command(async)]
#[allow(
    clippy::needless_pass_by_value,
    reason = "Tauri hands it over like this"
)]
pub fn stop_recording(hotkeys: State<'_, Hotkeys>) {
    hotkeys.outside.recorder.stop();
}

/// Lists the commands of the installed `komorebic` that a hotkey can run.
///
/// # Errors
///
/// Fails with a sentence for the user when `komorebic` can't be asked.
#[tauri::command(async)]
pub fn list_commands(hotkeys: State<'_, Hotkeys>) -> Result<Vec<CommandInfo>, String> {
    hotkeys
        .outside
        .komorebic
        .commands()
        .map_err(|error| error.to_string())
}

/// Describes what a command of `komorebic` needs.
///
/// # Errors
///
/// Fails with a sentence for the user when `komorebic` can't be asked.
#[tauri::command(async)]
pub fn describe_command(
    hotkeys: State<'_, Hotkeys>,
    name: &str,
) -> Result<Vec<ArgumentInfo>, String> {
    hotkeys
        .outside
        .komorebic
        .arguments(name)
        .map_err(|error| error.to_string())
}

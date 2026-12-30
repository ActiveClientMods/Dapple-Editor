//! What the window can do with the settings file.
//!
//! The window never names a path. It can only open the file that komorebi uses, or the one that the
//! user chose in the dialog of Windows.

use schema::Setting;
use tauri::{State, Window};
use tauri_plugin_dialog::DialogExt;
use tracing::error;

use super::Settings;
use super::check::FileCheck;
use super::review::Review;
use super::settings_edit::SettingsEdit;
use super::settings_file::{SettingChange, SettingsFile};
use crate::files::comparison::ComparedLine;
use crate::files::{EarlierVersion, FileOnDisk, Reapplied, SaveOutcome};
use crate::question::ask;
use crate::unsaved::may_go_on;

/// Opens the settings file that komorebi uses, or answers with nothing if there is none yet.
///
/// # Errors
///
/// Fails with a sentence for the user when the file can't be found or read.
#[tauri::command(async)]
pub fn find_settings(settings: State<'_, Settings>) -> Result<Option<SettingsFile>, String> {
    settings.find()
}

/// Lets the user choose a settings file and opens it. The answer is nothing when they choose none, or
/// when they want to keep changes that are not saved yet.
///
/// # Errors
///
/// Fails with a sentence for the user when the file can't be read.
#[tauri::command(async)]
pub fn choose_settings(
    window: Window,
    settings: State<'_, Settings>,
) -> Result<Option<SettingsFile>, String> {
    if !may_go_on(&window, settings.has_changes()) {
        return Ok(None);
    }
    let mut dialog = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Choose a settings file of komorebi")
        .add_filter("Settings (*.json)", &["json"]);
    if let Some(folder) = settings
        .path()
        .ok()
        .as_deref()
        .and_then(|path| path.parent())
    {
        dialog = dialog.set_directory(folder);
    }
    let Some(chosen) = dialog.blocking_pick_file() else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|cause| {
        error!(%cause, "The dialog chose something that is no file");
        "This can't be opened. Choose a file on this computer.".to_owned()
    })?;
    settings.open(&path).map(Some)
}

/// Reads the open file again, for example after it was corrected. Its changes are gone then, so the user
/// is asked first, unless they have already decided. The answer is nothing when they keep the changes.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or it can't be read.
#[tauri::command(async)]
pub fn read_settings_again(
    window: Window,
    settings: State<'_, Settings>,
    drops_changes: bool,
) -> Result<Option<SettingsFile>, String> {
    if !drops_changes && !may_go_on(&window, settings.has_changes()) {
        return Ok(None);
    }
    settings.open(&settings.path()?).map(Some)
}

/// Opens the file in the program that Windows uses for it.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or there is no program for it.
#[tauri::command(async)]
pub fn open_in_editor(settings: State<'_, Settings>) -> Result<(), String> {
    let path = settings.path()?;
    tauri_plugin_opener::open_path(&path, None::<&str>).map_err(|cause| {
        error!(%cause, "Could not open the settings file in another program");
        let path = path.display();
        format!("Windows can't open the file. Open \"{path}\" in a text editor instead.")
    })
}

/// Describes all settings that the installed komorebi knows.
///
/// # Errors
///
/// Fails with a sentence for the user when komorebi can't tell.
#[tauri::command(async)]
pub fn describe_settings(settings: State<'_, Settings>) -> Result<Vec<Setting>, String> {
    settings.describe()
}

/// Changes one setting. Nothing is saved yet.
///
/// # Errors
///
/// Fails with a sentence for the user when the change can't be made.
#[tauri::command(async)]
pub fn edit_settings(
    settings: State<'_, Settings>,
    edit: SettingsEdit,
) -> Result<SettingsFile, String> {
    settings.edit(edit)
}

/// Takes the last change back.
///
/// # Errors
///
/// Fails with a sentence for the user when no file can be edited.
#[tauri::command(async)]
pub fn undo_edit(settings: State<'_, Settings>) -> Result<SettingsFile, String> {
    settings.undo()
}

/// Brings the last undone change back.
///
/// # Errors
///
/// Fails with a sentence for the user when no file can be edited.
#[tauri::command(async)]
pub fn redo_edit(settings: State<'_, Settings>) -> Result<SettingsFile, String> {
    settings.redo()
}

/// Lets komorebi show the changes before they are saved, unless the user doesn't want that. The window calls
/// this after each change.
///
/// # Errors
///
/// Fails with a sentence for the user when komorebi refuses something. The changes stay.
#[tauri::command(async)]
pub fn show_changes(settings: State<'_, Settings>) -> Result<(), String> {
    settings.show_changes()
}

/// Shows what saving would do.
///
/// # Errors
///
/// Fails with a sentence for the user when nothing can be edited or komorebi doesn't answer.
#[tauri::command(async)]
pub fn review_settings(settings: State<'_, Settings>) -> Result<Review, String> {
    settings.review()
}

/// Checks the whole file with all changes, not only what was changed.
///
/// # Errors
///
/// Fails with a sentence for the user when nothing can be checked or komorebi doesn't answer.
#[tauri::command(async)]
pub fn check_settings(settings: State<'_, Settings>) -> Result<FileCheck, String> {
    settings.check_whole()
}

/// Saves all changes.
///
/// # Errors
///
/// Fails with a sentence for the user that says what happened to the file.
#[tauri::command(async)]
pub fn save_settings(settings: State<'_, Settings>) -> Result<SaveOutcome<SettingsFile>, String> {
    settings.save()
}

/// Looks whether somebody else changed the open file.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or it can't be read.
#[tauri::command(async)]
pub fn compare_with_disk(settings: State<'_, Settings>) -> Result<FileOnDisk, String> {
    settings.compare_with_disk()
}

/// Reads the open file again and makes the changes in it once more, as far as they fit.
///
/// # Errors
///
/// Fails with a sentence for the user when that isn't possible. The changes are then as before.
#[tauri::command(async)]
pub fn reapply_changes(
    settings: State<'_, Settings>,
) -> Result<Reapplied<SettingsFile, SettingChange>, String> {
    settings.reapply()
}

/// Lists the earlier versions of the open file, the newest one first.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or the list can't be read.
#[tauri::command(async)]
pub fn list_backups(settings: State<'_, Settings>) -> Result<Vec<EarlierVersion>, String> {
    settings.versions()?.list()
}

/// Shows which lines change when an earlier version is restored.
///
/// # Errors
///
/// Fails with a sentence for the user when the version can't be read.
#[tauri::command(async)]
pub fn compare_with_backup(
    settings: State<'_, Settings>,
    id: u64,
) -> Result<Vec<Vec<ComparedLine>>, String> {
    settings.compare_with_backup(id)
}

/// Deletes one earlier version of the open file for good, or all of them without an `id`. It asks first.
/// The answer is whether the user agreed.
///
/// # Errors
///
/// Fails with a sentence for the user when a version can't be deleted.
#[tauri::command(async)]
pub fn delete_backups(
    window: Window,
    settings: State<'_, Settings>,
    id: Option<u64>,
) -> Result<bool, String> {
    let text = match id {
        Some(_) => "Delete this backup? It can't be brought back.",
        None => {
            "Delete all backups of this file, also the first one? They can't be brought back. \
             Your settings stay as they are."
        }
    };
    if !ask(&window, text, "Delete", "Cancel").blocking_show() {
        return Ok(false);
    }
    settings.versions()?.delete(id).map(|()| true)
}

/// Replaces the file by an earlier version. The answer is nothing when the user wants to keep changes
/// that are not saved yet.
///
/// # Errors
///
/// Fails with a sentence for the user that says what happened to the file.
#[tauri::command(async)]
pub fn restore_backup(
    window: Window,
    settings: State<'_, Settings>,
    id: u64,
) -> Result<Option<SaveOutcome<SettingsFile>>, String> {
    if !may_go_on(&window, settings.has_changes()) {
        return Ok(None);
    }
    settings.restore(id).map(Some)
}

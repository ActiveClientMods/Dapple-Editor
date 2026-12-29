//! What the window can do with the settings file.
//!
//! The window never names a path. It can only open the file that komorebi uses, or the one that the
//! user chose in the dialog of Windows.

use schema::Setting;
use tauri::{State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tracing::error;

use super::Settings;
use super::settings_edit::SettingsEdit;
use super::settings_file::SettingsFile;

/// Opens the settings file that komorebi uses, or answers with nothing if there is none yet.
///
/// # Errors
///
/// Fails with a sentence for the user when the file can't be found or read.
#[tauri::command(async)]
pub fn find_settings(settings: State<'_, Settings>) -> Result<Option<SettingsFile>, String> {
    settings.find()
}

/// Lets the user choose a settings file and opens it. The answer is nothing when they choose none.
///
/// # Errors
///
/// Fails with a sentence for the user when the file can't be read.
#[tauri::command(async)]
pub fn choose_settings(
    window: WebviewWindow,
    settings: State<'_, Settings>,
) -> Result<Option<SettingsFile>, String> {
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

/// Reads the open file again, for example after it was corrected.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or it can't be read.
#[tauri::command(async)]
pub fn read_settings_again(settings: State<'_, Settings>) -> Result<SettingsFile, String> {
    settings.open(&settings.path()?)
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

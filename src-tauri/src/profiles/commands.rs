//! What the window can do with profiles. It only knows their names, and never a path.

use tauri::{State, Window};
use tracing::error;

use super::Profiles;
use crate::files::SaveOutcome;
use crate::files::comparison::ComparedLine;
use crate::question::ask;
use crate::settings::{ProfileView, Settings, SettingsFile};
use crate::unsaved::may_go_on;

/// Lists the profiles in the order of their names.
///
/// # Errors
///
/// Fails with a sentence for the user when no file is open or the list can't be read.
#[tauri::command(async)]
pub fn list_profiles(
    settings: State<'_, Settings>,
    profiles: State<'_, Profiles>,
) -> Result<Vec<ProfileView>, String> {
    settings.list_profiles(&profiles)
}

/// Shows which lines of the settings file change when a profile is used.
///
/// # Errors
///
/// Fails with a sentence for the user when the profile can't be read.
#[tauri::command(async)]
pub fn compare_with_profile(
    settings: State<'_, Settings>,
    profiles: State<'_, Profiles>,
    name: &str,
) -> Result<Vec<Vec<ComparedLine>>, String> {
    settings.compare_with_profile(&profiles, name)
}

/// Keeps the settings file under a new name, as it is on the disk.
///
/// # Errors
///
/// Fails with a sentence for the user when the name isn't allowed or the profile can't be written.
#[tauri::command(async)]
pub fn save_as_profile(
    settings: State<'_, Settings>,
    profiles: State<'_, Profiles>,
    name: &str,
) -> Result<(), String> {
    settings.save_as_profile(&profiles, name)
}

/// Replaces the content of a profile by the settings file, as it is on the disk. It asks first. The answer is
/// whether the user agreed.
///
/// # Errors
///
/// Fails with a sentence for the user when the profile can't be written.
#[tauri::command(async)]
pub fn update_profile(
    window: Window,
    settings: State<'_, Settings>,
    profiles: State<'_, Profiles>,
    name: &str,
) -> Result<bool, String> {
    let text = format!(
        "Put your settings as they are now into \"{name}\"? What it holds so far can't be brought back."
    );
    if !ask(&window, &text, "Update", "Cancel").blocking_show() {
        return Ok(false);
    }
    settings.update_profile(&profiles, name).map(|()| true)
}

/// Gives a profile another name.
///
/// # Errors
///
/// Fails with a sentence for the user when the name isn't allowed or Windows refuses it.
#[tauri::command(async)]
pub fn rename_profile(
    settings: State<'_, Settings>,
    profiles: State<'_, Profiles>,
    name: &str,
    new_name: &str,
) -> Result<(), String> {
    settings.rename_profile(&profiles, name, new_name)
}

/// Deletes a profile for good. It asks first. The answer is whether the user agreed.
///
/// # Errors
///
/// Fails with a sentence for the user when Windows refuses it.
#[tauri::command(async)]
pub fn delete_profile(
    window: Window,
    settings: State<'_, Settings>,
    profiles: State<'_, Profiles>,
    name: &str,
) -> Result<bool, String> {
    let text = format!(
        "Delete the profile \"{name}\"? It can't be brought back. Your settings stay as they are."
    );
    if !ask(&window, &text, "Delete", "Cancel").blocking_show() {
        return Ok(false);
    }
    settings.delete_profile(&profiles, name).map(|()| true)
}

/// Replaces the settings file by a profile. The answer is nothing when the user wants to keep changes that are not
/// saved yet.
///
/// # Errors
///
/// Fails with a sentence for the user that says what is wrong with the profile, or what happened to the file.
#[tauri::command(async)]
pub fn use_profile(
    window: Window,
    settings: State<'_, Settings>,
    profiles: State<'_, Profiles>,
    name: &str,
) -> Result<Option<SaveOutcome<SettingsFile>>, String> {
    if !may_go_on(&window, settings.has_changes()) {
        return Ok(None);
    }
    settings.use_profile(&profiles, name).map(Some)
}

/// Opens the folder with the files of the profiles.
///
/// # Errors
///
/// Fails with a sentence for the user when Windows can't show it.
#[tauri::command(async)]
pub fn open_profile_folder(profiles: State<'_, Profiles>) -> Result<(), String> {
    let folder = profiles.folder()?;
    tauri_plugin_opener::open_path(folder, None::<&str>).map_err(|cause| {
        error!(%cause, "Could not open the folder with the profiles");
        let folder = folder.display();
        format!("Windows can't show the folder. Open \"{folder}\" in the Explorer instead.")
    })
}

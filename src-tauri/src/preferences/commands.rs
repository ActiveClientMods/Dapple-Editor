//! What the window can do with the preferences.

use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, State};
use ts_rs::TS;

use super::{PreferenceStore, Preferences};

/// What the window has to know about Dapple itself.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AboutDapple {
    /// The version of the app.
    pub version: String,
    /// What the user chose.
    pub preferences: Preferences,
    /// Why the file with the preferences couldn't be read or written, as a sentence for the user.
    pub problem: Option<String>,
}

/// Tells the version and the preferences.
#[tauri::command(async)]
pub fn describe_dapple(store: State<'_, Arc<PreferenceStore>>) -> AboutDapple {
    AboutDapple {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        preferences: store.preferences(),
        problem: store.problem(),
    }
}

/// Keeps other preferences and uses them at once. The answer has those that count now.
///
/// # Errors
///
/// Fails with a sentence for the user when they can't be saved. The old ones count then.
#[tauri::command(async)]
pub fn change_preferences(
    app: AppHandle,
    store: State<'_, Arc<PreferenceStore>>,
    preferences: Preferences,
) -> Result<Preferences, String> {
    let preferences = store.change(preferences)?;
    app.set_theme(preferences.appearance.theme());
    Ok(preferences)
}

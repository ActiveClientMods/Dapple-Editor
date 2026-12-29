//! Dapple, a visual settings editor for the komorebi tiling window manager.

// A release build opens no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod log;
mod settings;
mod window;

use std::env;
use std::sync::Arc;

use komorebi::{Komorebi, Komorebic, SystemCommands};
use saving::WindowsFiles;
use tauri::Manager;

use self::settings::Settings;

/// Opens the window and runs the app until it is closed.
///
/// # Errors
///
/// Fails when Tauri can't start, for example because `WebView2` is missing.
fn main() -> tauri::Result<()> {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            log::open_log,
            log::window_entry::write_log,
            settings::commands::choose_settings,
            settings::commands::describe_settings,
            settings::commands::edit_settings,
            settings::commands::find_settings,
            settings::commands::open_in_editor,
            settings::commands::read_settings_again,
            settings::commands::redo_edit,
            settings::commands::undo_edit
        ])
        .setup(|app| {
            app.manage(log::start(&app.path().app_log_dir()?));
            app.manage(Settings::new(Box::new(komorebi()), Box::new(WindowsFiles)));
            window::open(app)
        });

    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());

    builder.run(tauri::generate_context!())
}

/// The program whose settings are edited.
fn komorebi() -> Komorebi {
    let komorebic = Komorebic::new("komorebic", Arc::new(SystemCommands));
    Komorebi::new(komorebic, env::var_os("KOMOREBI_CONFIG_HOME"))
}

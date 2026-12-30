//! Dapple, a visual settings editor for the komorebi tiling window manager.

// A release build opens no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod desktop;
mod log;
mod preferences;
mod question;
mod settings;
mod unsaved;
mod window;

use std::env;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use komorebi::{Komorebi, Komorebic};
use programs::SystemCommands;
use saving::{FileSystem, WindowsFiles};
use tauri::{Manager, RunEvent};

use self::preferences::PreferenceStore;
use self::settings::{OnlyInside, Settings};

/// Opens the window and runs the app until it is closed.
///
/// # Errors
///
/// Fails when Tauri can't start, for example because `WebView2` is missing.
fn main() -> tauri::Result<()> {
    let builder = tauri::Builder::default()
        // Has to be the first one, so that a second start ends before anything else happens
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::show(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            desktop::describe_desktop,
            desktop::list_windows,
            log::open_log,
            log::window_entry::write_log,
            preferences::commands::change_preferences,
            preferences::commands::describe_dapple,
            settings::commands::check_settings,
            settings::commands::choose_settings,
            settings::commands::compare_with_backup,
            settings::commands::compare_with_disk,
            settings::commands::delete_backups,
            settings::commands::describe_settings,
            settings::commands::edit_settings,
            settings::commands::find_settings,
            settings::commands::list_backups,
            settings::commands::open_in_editor,
            settings::commands::read_settings_again,
            settings::commands::reapply_changes,
            settings::commands::redo_edit,
            settings::commands::restore_backup,
            settings::commands::review_settings,
            settings::commands::save_settings,
            settings::commands::show_changes,
            settings::commands::undo_edit
        ])
        .setup(|app| {
            app.manage(log::start(&app.path().app_log_dir()?));
            let folder = app.path().app_local_data_dir()?;
            let preferences = Arc::new(PreferenceStore::open(files(&folder), folder.clone()));
            // Before the window opens, so that it never flashes in the other one
            app.set_theme(preferences.preferences().appearance.theme());
            app.manage(Arc::clone(&preferences));
            app.manage(Settings::new(
                Box::new(komorebi()),
                files(&folder),
                folder.join("backups"),
                preferences,
            ));
            window::open(app)
        })
        .on_window_event(unsaved::ask_before_closing);

    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());

    builder
        .build(tauri::generate_context!())?
        .run(|app, event| {
            if matches!(event, RunEvent::Exit) {
                app.state::<Settings>().stop_showing_changes();
            }
        });
    Ok(())
}

/// The program whose settings are edited. A build for development only talks to the stand-in next to it,
/// as Dapple also sends commands that change something.
fn komorebi() -> Komorebi {
    let program = if cfg!(debug_assertions) {
        // Without its place there is no program of this name, so nothing is found
        let own = env::current_exe().unwrap_or_else(|_| "missing/app".into());
        own.with_file_name("komorebic.exe").into_os_string()
    } else {
        "komorebic".into()
    };
    let komorebic = Komorebic::new(program, Arc::new(SystemCommands));
    Komorebi::new(komorebic, env::var_os("KOMOREBI_CONFIG_HOME"))
}

/// The files of this computer. A build for development only writes invented settings and what Dapple keeps
/// in its own `folder`. The scripts name the one with the settings. `KOMOREBI_CONFIG_HOME` isn't enough, as it can lead to real settings.
fn files(folder: &Path) -> Box<dyn FileSystem> {
    if !cfg!(debug_assertions) {
        return Box::new(WindowsFiles);
    }
    let invented = env::var_os("DAPPLE_INVENTED_SETTINGS").map(PathBuf::from);
    let folders = invented.into_iter().chain([folder.to_owned()]).collect();
    Box::new(OnlyInside::new(WindowsFiles, folders))
}

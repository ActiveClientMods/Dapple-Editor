//! Dapple, a visual settings editor for the komorebi tiling window manager.

// A release build opens no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod desktop;
mod files;
mod hotkeys;
mod log;
mod nothing_runs;
mod preferences;
mod profiles;
mod question;
mod settings;
mod start_failure;
mod unsaved;
mod window;

use std::env;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hotkey_programs::{
    AutoHotkey, KeyboardHook, Places, RunningScripts, RunningWhkds, Whkd, WindowsScripts,
    WindowsWhkds, character_on,
};
use komorebi::{Komorebi, Komorebic};
use programs::SystemCommands;
use saving::{FileSystem, WindowsFiles};
use tauri::{App, DeviceEventFilter, Manager, RunEvent};

use self::hotkeys::{Hotkeys, Outside};
use self::nothing_runs::NothingRuns;
use self::preferences::PreferenceStore;
use self::profiles::Profiles;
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
        // Tauri would ask Windows for every key as raw input. Windows then keeps the keys from the hook that
        // records them, as long as the window has the focus
        .device_event_filter(DeviceEventFilter::Always)
        .invoke_handler(tauri::generate_handler![
            desktop::describe_desktop,
            desktop::list_windows,
            hotkeys::commands::choose_hotkeys,
            hotkeys::commands::compare_hotkeys_with_disk,
            hotkeys::commands::compare_with_hotkey_backup,
            hotkeys::commands::delete_hotkey_backups,
            hotkeys::commands::describe_command,
            hotkeys::commands::edit_hotkeys,
            hotkeys::commands::find_hotkeys,
            hotkeys::commands::list_commands,
            hotkeys::commands::list_hotkey_backups,
            hotkeys::commands::read_hotkeys_again,
            hotkeys::commands::reapply_hotkeys,
            hotkeys::commands::record_keys,
            hotkeys::commands::redo_hotkeys,
            hotkeys::commands::restore_hotkey_backup,
            hotkeys::commands::review_hotkeys,
            hotkeys::commands::save_hotkeys,
            hotkeys::commands::show_hotkeys_in_folder,
            hotkeys::commands::stop_recording,
            hotkeys::commands::undo_hotkeys,
            log::open_log,
            log::window_entry::write_log,
            preferences::commands::change_preferences,
            preferences::commands::describe_dapple,
            profiles::commands::compare_with_profile,
            profiles::commands::delete_profile,
            profiles::commands::list_profiles,
            profiles::commands::open_profile_folder,
            profiles::commands::rename_profile,
            profiles::commands::save_as_profile,
            profiles::commands::update_profile,
            profiles::commands::use_profile,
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
        .setup(|app| prepare(app).inspect_err(|cause| start_failure::tell(&**cause)))
        .on_window_event(unsaved::ask_before_closing);

    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());

    builder
        .build(tauri::generate_context!())
        .inspect_err(|cause| start_failure::tell(cause))?
        .run(|app, event| {
            if matches!(event, RunEvent::Exit) {
                app.state::<Settings>().stop_showing_changes();
            }
        });
    Ok(())
}

/// Makes everything that the window needs, and opens it.
///
/// # Errors
///
/// Fails when Windows doesn't tell its folders, or when the window can't be opened.
fn prepare(app: &mut App) -> Result<(), Box<dyn Error>> {
    app.manage(log::start(&app.path().app_log_dir()?));
    let folder = app.path().app_local_data_dir()?;
    let preferences = Arc::new(PreferenceStore::open(files(&folder), folder.clone()));
    // Before the window opens, so that it never flashes in the other one
    app.set_theme(preferences.preferences().appearance.theme());
    app.manage(Arc::clone(&preferences));
    let backups = folder.join("backups");
    app.manage(Settings::new(
        Box::new(Komorebi::new(
            komorebic(),
            env::var_os("KOMOREBI_CONFIG_HOME"),
        )),
        files(&folder),
        backups.clone(),
        Arc::clone(&preferences),
    ));
    app.manage(Profiles::new(files(&folder), folder.join("profiles")));
    let outside = Outside {
        autohotkey: Box::new(autohotkey(files(&folder), app.path().home_dir().ok())),
        whkd: Box::new(whkd(files(&folder), app.path().home_dir().ok())),
        komorebic: komorebic(),
        recorder: Box::new(KeyboardHook::default()),
        character_on,
        files: files(&folder),
    };
    app.manage(Hotkeys::new(outside, backups, preferences));
    window::open(app)
}

/// The command line of komorebi. A build for development only talks to the stand-in next to it, as Dapple also
/// sends commands that change something.
fn komorebic() -> Komorebic {
    let program = if cfg!(debug_assertions) {
        own_folder().join("komorebic.exe").into_os_string()
    } else {
        "komorebic".into()
    };
    Komorebic::new(program, Arc::new(SystemCommands))
}

/// The program for hotkeys. A build for development only knows the stand-in next to it, looks for scripts only
/// among the invented settings, and believes that nothing runs. So it never touches a real script.
fn autohotkey(files: Box<dyn FileSystem>, home: Option<PathBuf>) -> AutoHotkey {
    let config = env::var_os("KOMOREBI_CONFIG_HOME").map(PathBuf::from);
    let (places, running): (_, Box<dyn RunningScripts>) = if cfg!(debug_assertions) {
        let places = Places {
            programs: vec![own_folder()],
            scripts: config.into_iter().collect(),
        };
        (places, Box::new(NothingRuns))
    } else {
        let installed = [
            ("ProgramFiles", "AutoHotkey"),
            ("LOCALAPPDATA", r"Programs\AutoHotkey"),
        ];
        let programs = installed
            .iter()
            .filter_map(|(variable, folder)| Some(Path::new(&env::var_os(variable)?).join(folder)))
            .flat_map(|folder| [folder.join("v2"), folder])
            .collect();
        let scripts = config.into_iter().chain(home).collect();
        (Places { programs, scripts }, Box::new(WindowsScripts))
    };
    AutoHotkey::new(places, files, Arc::new(SystemCommands), running)
}

/// The other program for hotkeys. A build for development looks for its file only among the invented settings, and
/// believes that nothing runs. So it never touches the real one.
fn whkd(files: Box<dyn FileSystem>, home: Option<PathBuf>) -> Whkd {
    let (folder, running): (_, Box<dyn RunningWhkds>) = if cfg!(debug_assertions) {
        (
            env::var_os("KOMOREBI_CONFIG_HOME").map(PathBuf::from),
            Box::new(NothingRuns),
        )
    } else {
        let config = env::var_os("WHKD_CONFIG_HOME").map(PathBuf::from);
        (
            config.or_else(|| home.map(|home| home.join(".config"))),
            Box::new(WindowsWhkds),
        )
    };
    Whkd::new(folder.map(|folder| folder.join("whkdrc")), files, running)
}

/// The folder of the app. Without its place there is no program in it, so nothing is found.
fn own_folder() -> PathBuf {
    let own = env::current_exe().unwrap_or_default();
    own.parent()
        .map_or_else(|| "missing".into(), Path::to_owned)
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

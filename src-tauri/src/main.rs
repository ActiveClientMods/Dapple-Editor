//! Dapple, a visual settings editor for the komorebi tiling window manager.

// A release build opens no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod log;
mod window;

use tauri::Manager;

/// Opens the window and runs the app until it is closed.
///
/// # Errors
///
/// Fails when Tauri can't start, for example because `WebView2` is missing.
fn main() -> tauri::Result<()> {
    let builder = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            log::open_log,
            log::window_entry::write_log
        ])
        .setup(|app| {
            app.manage(log::start(&app.path().app_log_dir()?));
            window::open(app)
        });

    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());

    builder.run(tauri::generate_context!())
}

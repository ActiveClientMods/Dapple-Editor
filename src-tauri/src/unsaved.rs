//! Asks before changes are lost that are not saved yet.

use tauri::{Manager, Runtime, Window, WindowEvent};
use tauri_plugin_dialog::MessageDialogBuilder;
use tracing::error;

use crate::hotkeys::Hotkeys;
use crate::question::ask;
use crate::settings::Settings;

/// Asks before the window closes while changes wait. Without changes it just closes.
pub fn ask_before_closing<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let settings = window.try_state::<Settings>();
    let hotkeys = window.try_state::<Hotkeys>();
    let has_changes = settings.is_some_and(|settings| settings.has_changes())
        || hotkeys.is_some_and(|hotkeys| hotkeys.has_changes());
    if !has_changes {
        return;
    }
    api.prevent_close();
    let window = window.clone();
    question(&window, "Close without saving").show(move |is_confirmed| {
        if is_confirmed && let Err(cause) = window.destroy() {
            error!(%cause, "The window can't be closed");
        }
    });
}

/// Asks before another file is opened while changes wait. Must not run in the main thread.
///
/// Returns whether the user goes on, which they always do without changes.
pub fn may_go_on<R: Runtime>(window: &Window<R>, has_changes: bool) -> bool {
    !has_changes || question(window, "Go on without them").blocking_show()
}

/// The question, with a button that gives the changes up.
fn question<R: Runtime>(window: &Window<R>, give_up: &str) -> MessageDialogBuilder<R> {
    let text = "Some changes are not saved yet. They will be lost.";
    ask(window, text, give_up, "Keep editing")
}

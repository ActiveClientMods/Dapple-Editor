//! Asks before changes are lost that are not saved yet.

use tauri::{Manager, Runtime, Window, WindowEvent};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogBuilder, MessageDialogButtons, MessageDialogKind,
};
use tracing::error;

use crate::settings::Settings;

/// Asks before the window closes while changes wait. Without changes it just closes.
pub fn ask_before_closing<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let has_changes = window
        .try_state::<Settings>()
        .is_some_and(|settings| settings.has_changes());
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
pub fn may_go_on<R: Runtime>(window: &Window<R>, settings: &Settings) -> bool {
    !settings.has_changes() || question(window, "Go on without them").blocking_show()
}

/// The question, with a button that gives the changes up.
fn question<R: Runtime>(window: &Window<R>, give_up: &str) -> MessageDialogBuilder<R> {
    window
        .dialog()
        .message("Some changes are not saved yet. They will be lost.")
        .title("Dapple")
        .kind(MessageDialogKind::Warning)
        .parent(window)
        .buttons(MessageDialogButtons::OkCancelCustom(
            give_up.to_owned(),
            "Keep editing".to_owned(),
        ))
}

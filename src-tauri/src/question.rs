//! Asks before something is lost.

use tauri::{Runtime, Window};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogBuilder, MessageDialogButtons, MessageDialogKind,
};

/// A question of Windows in front of `window`, with one button that goes on and one that doesn't.
pub fn ask<R: Runtime>(
    window: &Window<R>,
    text: &str,
    go_on: &str,
    stay: &str,
) -> MessageDialogBuilder<R> {
    window
        .dialog()
        .message(text)
        .title("Dapple")
        .kind(MessageDialogKind::Warning)
        .parent(window)
        .buttons(MessageDialogButtons::OkCancelCustom(
            go_on.to_owned(),
            stay.to_owned(),
        ))
}

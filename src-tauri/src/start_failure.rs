//! Tells the user when the app can't start. There is no window for it then, so Windows shows the text.

use std::error::Error;

use tracing::error;
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows::core::{HSTRING, w};

/// What the user reads. Nearly always, the part of Windows that shows the window is the reason.
const TEXT: &str = "Dapple can't start. Your settings are as they were.\n\n\
    Restart Windows and try again. If that doesn't help, repair \"Microsoft Edge WebView2 Runtime\" under \
    \"Installed apps\" in the settings of Windows. Dapple needs it to show its window.\n\n\
    The reason is in the log, in %LOCALAPPDATA%\\io.github.activeclientmods.dapple\\logs.";

/// Writes the reason to the log and waits until the user has read that the app can't start.
pub fn tell(cause: &dyn Error) {
    error!(%cause, "The app can't start");
    // SAFETY: both texts live until the call returns, and there is no window that it could belong to
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(TEXT),
            w!("Dapple"),
            MB_OK | MB_ICONERROR,
        );
    }
}

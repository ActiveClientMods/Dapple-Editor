//! What the user reads about the program that runs the hotkeys.

use std::io;

use hotkey_programs::{Checked, Started};
use hotkeys::Program;

/// What to say when nobody could look for mistakes.
pub fn about_check(checked: Checked) -> Option<&'static str> {
    match checked {
        Checked::Right | Checked::NotNeeded => None,
        Checked::Unknown => Some(
            "Nobody looked for mistakes in the script, as AutoHotkey 2 isn't installed in its usual place.",
        ),
    }
}

/// Says whether the program uses the new file.
pub fn about_start(program: Program, started: &io::Result<Started>) -> &'static str {
    match (program, started) {
        (Program::AutoHotkey, Ok(Started::Again)) => "AutoHotkey uses the new hotkeys.",
        (Program::AutoHotkey, Ok(Started::NotRunning)) => {
            "AutoHotkey isn't running this script. Start it to use the hotkeys."
        }
        (Program::AutoHotkey, Ok(Started::Failed) | Err(_)) => {
            "AutoHotkey still uses the old hotkeys. Start the script again yourself."
        }
        (Program::Whkd, Ok(Started::Again)) => "whkd uses the new hotkeys.",
        (Program::Whkd, Ok(Started::NotRunning)) => {
            "whkd isn't running with this file. Start it to use the hotkeys."
        }
        (Program::Whkd, Ok(Started::Failed)) => {
            "whkd didn't start with the new file, so it still uses the old hotkeys. Restore the backup from before."
        }
        (Program::Whkd, Err(_)) => {
            "whkd still uses the old hotkeys. End it and start it again yourself."
        }
    }
}

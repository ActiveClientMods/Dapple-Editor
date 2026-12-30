//! Short ways to write the tests.

#![allow(
    dead_code,
    clippy::unwrap_used,
    reason = "each test file uses a part of it, and a wrong name should stop the test"
)]

use hotkeys::{Action, Edit, EditError, HotkeyId, NewAction, Script};

/// An invented script with everything that people usually have.
pub const INVENTED: &str = include_str!("../../../../tests/fixtures/hotkeys.ahk");

/// Reads a script.
pub fn script(text: &str) -> Script {
    Script::from_text(text.to_owned())
}

/// Each hotkey as one line: its keys and what it does.
pub fn listed(script: &Script) -> Vec<String> {
    let action = |action: &Action| match action {
        Action::Command(command) => format!("> {command}"),
        Action::Code(code) => code.clone(),
        Action::LikeNext => "(like next)".to_owned(),
        Action::Function => "(function)".to_owned(),
    };
    let line = |one: &hotkeys::Hotkey| format!("{}: {}", one.keys.text(), action(&one.action));
    script.hotkeys().iter().map(line).collect()
}

/// Names the first hotkey with these keys.
pub fn id(script: &Script, keys: &str) -> HotkeyId {
    let index = script
        .hotkeys()
        .iter()
        .position(|one| one.keys.to_script() == keys)
        .unwrap();
    HotkeyId {
        index,
        keys: keys.to_owned(),
    }
}

/// Runs a command.
pub fn command(text: &str) -> NewAction {
    NewAction::Command(text.to_owned())
}

/// Runs other code.
pub fn code(text: &str) -> NewAction {
    NewAction::Code(text.to_owned())
}

/// Gives a hotkey other keys and returns the new text.
pub fn set_keys(text: &str, hotkey: &str, keys: &str) -> Result<String, EditError> {
    let script = script(text);
    let edit = Edit::SetKeys {
        hotkey: id(&script, hotkey),
        keys: keys.to_owned(),
    };
    script.apply(&edit).map(|changed| changed.text().to_owned())
}

/// Lets a hotkey do something else and returns the new text.
pub fn set_action(text: &str, hotkey: &str, action: NewAction) -> Result<String, EditError> {
    let script = script(text);
    let edit = Edit::SetAction {
        hotkey: id(&script, hotkey),
        action,
    };
    script.apply(&edit).map(|changed| changed.text().to_owned())
}

/// Removes a hotkey and returns the new text.
pub fn remove(text: &str, hotkey: &str) -> Result<String, EditError> {
    let script = script(text);
    let edit = Edit::Remove {
        hotkey: id(&script, hotkey),
    };
    script.apply(&edit).map(|changed| changed.text().to_owned())
}

/// Adds a hotkey and returns the new text.
pub fn add(
    text: &str,
    after: Option<&str>,
    keys: &str,
    action: NewAction,
) -> Result<String, EditError> {
    let script = script(text);
    let after = after.map(|keys| id(&script, keys));
    let edit = Edit::Add {
        after,
        keys: keys.to_owned(),
        action,
    };
    script.apply(&edit).map(|changed| changed.text().to_owned())
}

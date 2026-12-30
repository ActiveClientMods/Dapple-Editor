//! Short ways to write the tests about files for `whkd`.

#![allow(
    dead_code,
    clippy::unwrap_used,
    reason = "each test file uses a part of it, and a wrong name should stop the test"
)]

use hotkeys::{Edit, EditError, HotkeyId, KeyLayout, NewAction, OpenError, Whkdrc};

/// An invented file with everything that people usually have.
pub const INVENTED: &str = include_str!("../../../../tests/fixtures/whkdrc");

/// A keyboard with the signs of the United States.
pub fn layout() -> KeyLayout {
    KeyLayout::new(|key| match key {
        0xBA => Some(';'),
        0xBB => Some('='),
        0xBC => Some(','),
        0xBD => Some('-'),
        0xBE => Some('.'),
        0xBF => Some('/'),
        0xC0 => Some('`'),
        0xDB => Some('['),
        // The one next to the left Shift key has the same sign
        0xDC | 0xE2 => Some('\\'),
        0xDD => Some(']'),
        0xDE => Some('\''),
        0x30..=0x39 | 0x41..=0x5A => Some(char::from(key)),
        _ => None,
    })
}

/// Reads a file.
pub fn read(text: &str) -> Result<Whkdrc, OpenError> {
    Whkdrc::from_bytes(text.as_bytes(), &layout())
}

/// Reads hotkeys, with the shell before them.
pub fn with_shell(hotkeys: &str) -> Result<Whkdrc, OpenError> {
    read(&format!(".shell cmd\n{hotkeys}"))
}

/// Names the first hotkey with these keys, as the file writes them.
pub fn id(file: &Whkdrc, keys: &str) -> HotkeyId {
    super::id_in(&file.clone().into(), keys)
}

/// Makes a change and returns the new text.
fn change(text: &str, edit: impl FnOnce(&Whkdrc) -> Edit) -> Result<String, EditError> {
    let file = read(text).unwrap();
    file.apply(&edit(&file))
        .map(|changed| changed.text().to_owned())
}

/// Gives a hotkey other keys and returns the new text.
pub fn set_keys(text: &str, hotkey: &str, keys: &str) -> Result<String, EditError> {
    change(text, |file| Edit::SetKeys {
        hotkey: id(file, hotkey),
        keys: keys.to_owned(),
    })
}

/// Lets a hotkey do something else and returns the new text.
pub fn set_action(text: &str, hotkey: &str, action: NewAction) -> Result<String, EditError> {
    change(text, |file| Edit::SetAction {
        hotkey: id(file, hotkey),
        action,
    })
}

/// Corrects the first lines that can't be read and returns the new text.
pub fn correct(text: &str, new: &str) -> Result<String, EditError> {
    change(text, |file| Edit::Correct {
        broken: file.broken()[0].id(),
        text: new.to_owned(),
    })
}

/// Removes a hotkey and returns the new text.
pub fn remove(text: &str, hotkey: &str) -> Result<String, EditError> {
    change(text, |file| Edit::Remove {
        hotkey: id(file, hotkey),
    })
}

/// Adds a hotkey and returns the new text.
pub fn add(
    text: &str,
    after: Option<&str>,
    keys: &str,
    action: NewAction,
) -> Result<String, EditError> {
    change(text, |file| Edit::Add {
        after: after.map(|keys| id(file, keys)),
        keys: keys.to_owned(),
        action,
    })
}

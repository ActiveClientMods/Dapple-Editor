//! The names of keys, as scripts write them and as people read them.

/// A key with more than one character in its name.
struct Name {
    /// How a script writes it.
    written: &'static str,
    /// How people read it.
    shown: &'static str,
    /// What else means the same key, in lower case and without spaces.
    others: &'static [&'static str],
}

/// Describes one key.
const fn key(written: &'static str, shown: &'static str, others: &'static [&'static str]) -> Name {
    Name {
        written,
        shown,
        others,
    }
}

/// All keys with a name that people read in another way than scripts write it, or that have several names.
const NAMES: &[Name] = &[
    key("Enter", "Enter", &["return"]),
    key("Esc", "Esc", &["escape"]),
    key("Space", "Space", &["spacebar"]),
    key("Tab", "Tab", &[]),
    key("Backspace", "Backspace", &["bs"]),
    key("Del", "Delete", &["delete"]),
    key("Ins", "Insert", &["insert"]),
    key("Home", "Home", &[]),
    key("End", "End", &[]),
    key("PgUp", "Page Up", &["pageup"]),
    key("PgDn", "Page Down", &["pagedown"]),
    key("Up", "Up", &["arrowup"]),
    key("Down", "Down", &["arrowdown"]),
    key("Left", "Left", &["arrowleft"]),
    key("Right", "Right", &["arrowright"]),
    key("CapsLock", "Caps Lock", &[]),
    key("ScrollLock", "Scroll Lock", &[]),
    key("NumLock", "Num Lock", &[]),
    key("PrintScreen", "Print Screen", &["prtsc"]),
    key("Pause", "Pause", &[]),
    key("CtrlBreak", "Ctrl Break", &[]),
    key("AppsKey", "Menu key", &["contextmenu"]),
    key("Help", "Help", &[]),
    key("Sleep", "Sleep", &[]),
    key("LButton", "Left mouse button", &["leftclick"]),
    key("RButton", "Right mouse button", &["rightclick"]),
    key("MButton", "Middle mouse button", &["middleclick"]),
    key("XButton1", "Mouse button 4", &[]),
    key("XButton2", "Mouse button 5", &[]),
    key("WheelUp", "Wheel up", &[]),
    key("WheelDown", "Wheel down", &[]),
    key("WheelLeft", "Wheel left", &[]),
    key("WheelRight", "Wheel right", &[]),
    key("NumpadAdd", "Numpad +", &[]),
    key("NumpadSub", "Numpad -", &[]),
    key("NumpadMult", "Numpad *", &[]),
    key("NumpadDiv", "Numpad /", &[]),
    key("NumpadDot", "Numpad .", &[]),
    key("NumpadEnter", "Numpad Enter", &[]),
    key("NumpadDel", "Numpad Delete", &[]),
    key("NumpadIns", "Numpad Insert", &[]),
    key("NumpadHome", "Numpad Home", &[]),
    key("NumpadEnd", "Numpad End", &[]),
    key("NumpadPgUp", "Numpad Page Up", &[]),
    key("NumpadPgDn", "Numpad Page Down", &[]),
    key("NumpadUp", "Numpad Up", &[]),
    key("NumpadDown", "Numpad Down", &[]),
    key("NumpadLeft", "Numpad Left", &[]),
    key("NumpadRight", "Numpad Right", &[]),
    key("NumpadClear", "Numpad Clear", &[]),
    key("Volume_Mute", "Mute", &[]),
    key("Volume_Up", "Volume Up", &[]),
    key("Volume_Down", "Volume Down", &[]),
    key("Media_Next", "Next track", &[]),
    key("Media_Prev", "Previous track", &[]),
    key("Media_Stop", "Stop", &[]),
    key("Media_Play_Pause", "Play or pause", &["playpause"]),
    key("Browser_Back", "Browser Back", &[]),
    key("Browser_Forward", "Browser Forward", &[]),
    key("Browser_Refresh", "Browser Refresh", &[]),
    key("Browser_Stop", "Browser Stop", &[]),
    key("Browser_Search", "Browser Search", &[]),
    key("Browser_Favorites", "Browser Favorites", &[]),
    key("Browser_Home", "Browser Home", &[]),
    key("Launch_Mail", "Launch Mail", &[]),
    key("Launch_Media", "Launch Media", &[]),
    key("Launch_App1", "Launch App 1", &[]),
    key("Launch_App2", "Launch App 2", &[]),
    key("LCtrl", "Left Ctrl", &["lcontrol"]),
    key("RCtrl", "Right Ctrl", &["rcontrol"]),
    key("LAlt", "Left Alt", &[]),
    key("RAlt", "Right Alt", &[]),
    key("LShift", "Left Shift", &[]),
    key("RShift", "Right Shift", &[]),
    key("LWin", "Left Win", &[]),
    key("RWin", "Right Win", &[]),
    key("Ctrl", "Ctrl", &["control"]),
    key("Alt", "Alt", &[]),
    key("Shift", "Shift", &[]),
];

/// A name without the differences that nobody means.
pub fn simple(name: &str) -> String {
    name.chars()
        .filter(|character| !matches!(character, ' ' | '_'))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Finds a key by any of its names, and returns how a script writes it. Nothing means that `AutoHotkey` has
/// no such key.
pub fn find(name: &str) -> Option<String> {
    let mut characters = name.chars();
    if let (Some(only), None) = (characters.next(), characters.next()) {
        let is_possible = !only.is_whitespace() && !only.is_control();
        return is_possible.then(|| only.to_lowercase().collect());
    }
    let wanted = simple(name);
    let is_known = |one: &&Name| {
        simple(one.written) == wanted
            || simple(one.shown) == wanted
            || one.others.contains(&wanted.as_str())
    };
    if let Some(found) = NAMES.iter().find(is_known) {
        return Some(found.written.to_owned());
    }
    match wanted.as_str() {
        "plus" => return Some("+".to_owned()),
        "minus" => return Some("-".to_owned()),
        "comma" => return Some(",".to_owned()),
        "period" | "dot" => return Some(".".to_owned()),
        _ => {}
    }
    numbered(&wanted, "f", 1..=24, "F")
        .or_else(|| numbered(&wanted, "numpad", 0..=9, "Numpad"))
        .or_else(|| numbered(&wanted, "joy", 1..=32, "Joy"))
        .or_else(|| is_code(&wanted).then(|| name.to_owned()))
}

/// Reads a key such as F5.
fn numbered(
    name: &str,
    start: &str,
    allowed: std::ops::RangeInclusive<u8>,
    written: &str,
) -> Option<String> {
    let number = name.strip_prefix(start)?;
    let value: u8 = number.parse().ok()?;
    // "F05" would be read as a number too
    let is_usual = value.to_string() == number;
    (is_usual && allowed.contains(&value)).then(|| format!("{written}{value}"))
}

/// Whether a key is written as its number, such as `vk1B`, `sc01E` or `vk1Bsc001`.
fn is_code(name: &str) -> bool {
    let is_number = |text: &str, most: usize| {
        (1..=most).contains(&text.len()) && text.chars().all(|one| one.is_ascii_hexdigit())
    };
    match (name.strip_prefix("vk"), name.strip_prefix("sc")) {
        (Some(rest), _) => match rest.split_once("sc") {
            Some((key, scan)) => is_number(key, 2) && is_number(scan, 3),
            None => is_number(rest, 2),
        },
        (_, Some(scan)) => is_number(scan, 3),
        _ => false,
    }
}

/// How people read a key that is written in this way.
pub fn shown(written: &str) -> String {
    let mut characters = written.chars();
    if let (Some(only), None) = (characters.next(), characters.next()) {
        // Some letters, such as ß, have more than one character in upper case
        let upper: Vec<char> = only.to_uppercase().collect();
        return if upper.len() == 1 {
            upper.into_iter().collect()
        } else {
            written.to_owned()
        };
    }
    let wanted = simple(written);
    let found = NAMES
        .iter()
        .find(|one| simple(one.written) == wanted || one.others.contains(&wanted.as_str()));
    match (found, wanted.strip_prefix("numpad")) {
        (Some(name), _) => name.shown.to_owned(),
        (None, Some(rest)) => format!("Numpad {rest}"),
        // The same key in the usual spelling, such as F5 for f5
        (None, None) => find(written).unwrap_or_else(|| written.to_owned()),
    }
}

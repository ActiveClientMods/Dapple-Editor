//! The names that `whkd` has for keys.

use std::ops::RangeInclusive;

use crate::key_names::find;

/// The names of the same key: the one that a script writes, and the one of `whkd`.
///
/// Keys without a name in scripts have their number there.
const NAMES: [(&str, &str); 53] = [
    ("Enter", "return"),
    ("Esc", "escape"),
    ("Space", "space"),
    ("Tab", "tab"),
    ("Backspace", "back"),
    ("Del", "delete"),
    ("Ins", "insert"),
    ("Home", "home"),
    ("End", "end"),
    ("PgUp", "prior"),
    ("PgDn", "next"),
    ("Up", "up"),
    ("Down", "down"),
    ("Left", "left"),
    ("Right", "right"),
    ("CapsLock", "capital"),
    ("ScrollLock", "scroll"),
    ("NumLock", "numlock"),
    ("PrintScreen", "snapshot"),
    ("Pause", "pause"),
    ("AppsKey", "apps"),
    ("Help", "help"),
    ("Sleep", "sleep"),
    ("NumpadClear", "clear"),
    ("NumpadAdd", "add"),
    ("NumpadSub", "subtract"),
    ("NumpadMult", "multiply"),
    ("NumpadDiv", "divide"),
    ("NumpadDot", "decimal"),
    ("Volume_Mute", "volume_mute"),
    ("Volume_Up", "volume_up"),
    ("Volume_Down", "volume_down"),
    ("Media_Next", "media_next_track"),
    ("Media_Prev", "media_prev_track"),
    ("Media_Stop", "media_stop"),
    ("Media_Play_Pause", "media_play_pause"),
    ("Browser_Back", "browser_back"),
    ("Browser_Forward", "browser_forward"),
    ("Browser_Refresh", "browser_refresh"),
    ("Browser_Stop", "browser_stop"),
    ("Browser_Search", "browser_search"),
    ("Browser_Favorites", "browser_favorites"),
    ("Browser_Home", "browser_home"),
    ("Launch_Mail", "launch_mail"),
    ("Launch_Media", "launch_media_select"),
    ("Launch_App1", "launch_app1"),
    ("Launch_App2", "launch_app2"),
    ("vk29", "select"),
    ("vk2A", "print"),
    ("vk2B", "execute"),
    ("vk6C", "separator"),
    ("vkFA", "play"),
    ("vkFB", "zoom"),
];

/// The highest numbers of the keys F1 to F24 and of those in the number block.
const NUMBERED: [(&str, RangeInclusive<u8>); 2] = [("f", 1..=24), ("numpad", 0..=9)];

/// Finds a key by the name that `whkd` has for it, in lower case, and returns the one of a script.
pub fn from_whkd(name: &str) -> Option<String> {
    let named = NAMES.iter().find(|(_, whkd)| *whkd == name);
    named
        .map(|(script, _)| (*script).to_owned())
        .or_else(|| find(name).filter(|_| numbered(name)))
}

/// Finds the name that `whkd` has for a key of a script.
pub fn to_whkd(name: &str) -> Option<String> {
    let named = NAMES
        .iter()
        .find(|(script, _)| script.eq_ignore_ascii_case(name));
    let lower = name.to_lowercase();
    named
        .map(|(_, whkd)| (*whkd).to_owned())
        .or_else(|| numbered(&lower).then_some(lower))
}

/// Whether this is a key such as `f5` or `numpad5`.
fn numbered(name: &str) -> bool {
    NUMBERED.iter().any(|(start, allowed)| {
        let number = name.strip_prefix(start).unwrap_or_default();
        number
            .parse::<u8>()
            .is_ok_and(|value| allowed.contains(&value) && value.to_string() == number)
    })
}

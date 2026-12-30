//! Keys as `whkd` writes them, for example `alt + shift + h`.

use super::key_layout::KeyLayout;
use super::key_names::{from_whkd, to_whkd};
use super::mistake::WhkdMistake;
use crate::key_names::find;
use crate::keys::{Keys, KeysError, Kind, Modifier, Side};

/// The names of held keys. The first one for each is the one that Dapple writes.
const HELD: [(&str, Modifier); 18] = [
    ("ctrl", (Kind::Ctrl, Side::Both)),
    ("control", (Kind::Ctrl, Side::Both)),
    ("lctrl", (Kind::Ctrl, Side::Left)),
    ("lcontrol", (Kind::Ctrl, Side::Left)),
    ("rctrl", (Kind::Ctrl, Side::Right)),
    ("rcontrol", (Kind::Ctrl, Side::Right)),
    ("win", (Kind::Win, Side::Both)),
    ("lwin", (Kind::Win, Side::Left)),
    ("rwin", (Kind::Win, Side::Right)),
    ("alt", (Kind::Alt, Side::Both)),
    ("menu", (Kind::Alt, Side::Both)),
    ("lalt", (Kind::Alt, Side::Left)),
    ("lmenu", (Kind::Alt, Side::Left)),
    ("ralt", (Kind::Alt, Side::Right)),
    ("rmenu", (Kind::Alt, Side::Right)),
    ("shift", (Kind::Shift, Side::Both)),
    ("lshift", (Kind::Shift, Side::Left)),
    ("rshift", (Kind::Shift, Side::Right)),
];

/// Held keys that can also be pressed alone, as a script and as `whkd` writes them.
const ALONE: [(&str, &str); 11] = [
    ("Ctrl", "ctrl"),
    ("LCtrl", "lctrl"),
    ("RCtrl", "rctrl"),
    ("LWin", "lwin"),
    ("RWin", "rwin"),
    ("Alt", "alt"),
    ("LAlt", "lalt"),
    ("RAlt", "ralt"),
    ("Shift", "shift"),
    ("LShift", "lshift"),
    ("RShift", "rshift"),
];

/// What can stand in front of each name.
const START: &str = "vk_";

/// Reads keys.
pub fn read(text: &str, layout: &KeyLayout) -> Result<Keys, WhkdMistake> {
    let names: Vec<String> = text.split('+').map(simple).collect();
    let (last, held) = names.split_last().ok_or(WhkdMistake::NoSign)?;
    if held.is_empty()
        && let Some((script, _)) = ALONE.iter().find(|(_, one)| one == last)
    {
        return Ok(Keys::single(script));
    }
    let mut modifiers = Vec::new();
    let mut other = None;
    for name in held {
        match held_key(name) {
            Some(modifier) if other.is_none() => modifiers.push(modifier),
            None if other.is_none() => other = Some(key(name, layout)?),
            _ => return Err(WhkdMistake::Order),
        }
    }
    if held_key(last).is_some() {
        return Err(WhkdMistake::Order);
    }
    Ok(Keys {
        options: String::new(),
        modifiers,
        held: other,
        key: key(last, layout)?,
        is_up: false,
    })
}

/// Writes keys. Fails when `whkd` has no name for one of them.
pub fn write(keys: &Keys, layout: &KeyLayout) -> Result<String, KeysError> {
    let is_plain = keys.options.is_empty() && !keys.is_up;
    if !is_plain {
        return Err(KeysError::NotInWhkd(keys.to_script()));
    }
    let name = |key: &String| {
        let alone = ALONE.iter().find(|(script, _)| script == key);
        let named = to_whkd(key)
            .or_else(|| layout.name_of(key).map(str::to_owned))
            .or_else(|| alone.map(|(_, whkd)| (*whkd).to_owned()));
        named.ok_or_else(|| KeysError::NotInWhkd(crate::key_names::shown(key)))
    };
    let modifiers = keys.modifiers.iter().filter_map(|modifier| {
        let found = HELD.iter().find(|(_, one)| one == modifier)?;
        Some(found.0.to_owned())
    });
    let mut names: Vec<String> = modifiers.collect();
    for key in keys.held.iter().chain([&keys.key]) {
        names.push(name(key)?);
    }
    Ok(names.join(" + "))
}

/// A name in lower case and without its start.
fn simple(name: &str) -> String {
    let name = name.trim().to_lowercase();
    name.strip_prefix(START).unwrap_or(&name).to_owned()
}

/// Finds a held key by its name.
fn held_key(name: &str) -> Option<Modifier> {
    let found = HELD.iter().find(|(one, _)| *one == name);
    found.map(|(_, modifier)| *modifier)
}

/// Finds any other key by its name.
fn key(name: &str, layout: &KeyLayout) -> Result<String, WhkdMistake> {
    from_whkd(name)
        .or_else(|| layout.key_named(name))
        .ok_or_else(|| match right_name(name) {
            Some(right) => WhkdMistake::Called {
                written: name.to_owned(),
                right,
            },
            None if name.contains('/') => WhkdMistake::Either,
            None => WhkdMistake::Key(name.to_owned()),
        })
}

/// The name that `whkd` has for a key with another usual name, such as `enter`.
fn right_name(name: &str) -> Option<String> {
    let is_known = from_whkd(name).is_some() || held_key(name).is_some();
    find(name)
        .filter(|_| !is_known)
        .and_then(|key| to_whkd(&key))
}

/// Writes keys with the names that `whkd` has for them. The spaces between them stay.
pub fn with_right_names(written: &str) -> String {
    let right = |part: &str| {
        let name = part.trim();
        right_name(&simple(name))
            .map_or_else(|| part.to_owned(), |right| part.replace(name, &right))
    };
    written.split('+').map(right).collect::<Vec<_>>().join("+")
}

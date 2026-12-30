//! What was pressed since a recording started.

/// A key, as Windows numbers it.
pub type KeyCode = u8;

/// The numbers of the keys that are held together with another one.
mod held {
    use super::KeyCode;

    /// Left Shift.
    pub const LEFT_SHIFT: KeyCode = 0xA0;
    /// Right Shift.
    pub const RIGHT_SHIFT: KeyCode = 0xA1;
    /// Left Ctrl.
    pub const LEFT_CTRL: KeyCode = 0xA2;
    /// Right Ctrl.
    pub const RIGHT_CTRL: KeyCode = 0xA3;
    /// Left Alt.
    pub const LEFT_ALT: KeyCode = 0xA4;
    /// Right Alt, which is Alt Gr on many keyboards.
    pub const RIGHT_ALT: KeyCode = 0xA5;
    /// The left Windows key.
    pub const LEFT_WIN: KeyCode = 0x5B;
    /// The right Windows key.
    pub const RIGHT_WIN: KeyCode = 0x5C;
    /// All of them.
    pub const ALL: [KeyCode; 8] = [
        LEFT_SHIFT,
        RIGHT_SHIFT,
        LEFT_CTRL,
        RIGHT_CTRL,
        LEFT_ALT,
        RIGHT_ALT,
        LEFT_WIN,
        RIGHT_WIN,
    ];
}

/// Something that happens to a key.
#[derive(Debug, Clone, Copy)]
pub struct KeyEvent {
    /// The key.
    pub key: KeyCode,
    /// Whether it is one of the additional keys that a keyboard got later. This tells the arrows from those of
    /// the number block.
    pub is_extended: bool,
    /// Whether it goes down. Otherwise it is let go.
    pub is_down: bool,
}

/// A recording.
pub struct Recording {
    /// The character on a key without Shift, on the keyboard of the user.
    character_on: fn(KeyCode) -> Option<char>,
    /// The keys that are held now and that no program heard of.
    hidden: Vec<KeyCode>,
    /// The key that ended the recording, and all keys as a script writes them.
    result: Option<(KeyCode, String)>,
    /// Whether the last key was let go.
    is_over: bool,
}

impl Recording {
    /// Starts without a key.
    pub fn new(character_on: fn(KeyCode) -> Option<char>) -> Self {
        Self {
            character_on,
            hidden: Vec::new(),
            result: None,
            is_over: false,
        }
    }

    /// Takes a key. Returns whether it has to be kept from all programs.
    pub fn take(&mut self, event: KeyEvent) -> bool {
        let KeyEvent { key, is_down, .. } = event;
        if !is_down {
            let is_last = self.result.as_ref().is_some_and(|(last, _)| *last == key);
            self.is_over |= is_last;
            let place = self.hidden.iter().position(|one| *one == key);
            // A key that went down before the recording has to go up for the others too
            return place.map(|place| self.hidden.swap_remove(place)).is_some();
        }
        if !self.hidden.contains(&key) {
            self.hidden.push(key);
        }
        if self.result.is_none() && !held::ALL.contains(&key) {
            let name = name_of(event, self.character_on);
            self.result = Some((key, format!("{}{name}", self.signs())));
        }
        true
    }

    /// The keys as a script writes them, when the last one is let go. Before that, it would repeat itself in
    /// the window.
    pub fn result(&self) -> Option<&str> {
        self.result
            .as_ref()
            .filter(|_| self.is_over)
            .map(|(_, keys)| keys.as_str())
    }

    /// The signs of a script for the keys that are held.
    fn signs(&self) -> String {
        let is_held = |keys: &[KeyCode]| keys.iter().any(|key| self.hidden.contains(key));
        // Windows presses both for Alt Gr
        let is_alt_gr = is_held(&[held::LEFT_CTRL]) && is_held(&[held::RIGHT_ALT]);
        let mut signs = String::new();
        if is_alt_gr {
            signs.push_str("<^>!");
        } else if is_held(&[held::LEFT_CTRL, held::RIGHT_CTRL]) {
            signs.push('^');
        }
        if is_held(&[held::LEFT_WIN, held::RIGHT_WIN]) {
            signs.push('#');
        }
        if !is_alt_gr && is_held(&[held::LEFT_ALT, held::RIGHT_ALT]) {
            signs.push('!');
        }
        if is_held(&[held::LEFT_SHIFT, held::RIGHT_SHIFT]) {
            signs.push('+');
        }
        signs
    }
}

/// How a script names a key.
fn name_of(event: KeyEvent, character_on: fn(KeyCode) -> Option<char>) -> String {
    let KeyEvent {
        key, is_extended, ..
    } = event;
    // Without Num Lock, the number block has the same keys as the block next to it
    let numpad = |name: &str| {
        if is_extended {
            name.to_owned()
        } else {
            format!("Numpad{name}")
        }
    };
    match key {
        0x08 => "Backspace".to_owned(),
        0x09 => "Tab".to_owned(),
        0x0C => "NumpadClear".to_owned(),
        0x0D if is_extended => "NumpadEnter".to_owned(),
        0x0D => "Enter".to_owned(),
        0x13 => "Pause".to_owned(),
        0x14 => "CapsLock".to_owned(),
        0x1B => "Esc".to_owned(),
        0x20 => "Space".to_owned(),
        0x21 => numpad("PgUp"),
        0x22 => numpad("PgDn"),
        0x23 => numpad("End"),
        0x24 => numpad("Home"),
        0x25 => numpad("Left"),
        0x26 => numpad("Up"),
        0x27 => numpad("Right"),
        0x28 => numpad("Down"),
        0x2C => "PrintScreen".to_owned(),
        0x2D => numpad("Ins"),
        0x2E => numpad("Del"),
        0x30..=0x39 | 0x41..=0x5A => char::from(key).to_ascii_lowercase().to_string(),
        0x5D => "AppsKey".to_owned(),
        0x60..=0x69 => format!("Numpad{}", key - 0x60),
        0x6A => "NumpadMult".to_owned(),
        0x6B => "NumpadAdd".to_owned(),
        0x6D => "NumpadSub".to_owned(),
        0x6E => "NumpadDot".to_owned(),
        0x6F => "NumpadDiv".to_owned(),
        0x70..=0x87 => format!("F{}", key - 0x6F),
        0x90 => "NumLock".to_owned(),
        0x91 => "ScrollLock".to_owned(),
        0xAD => "Volume_Mute".to_owned(),
        0xAE => "Volume_Down".to_owned(),
        0xAF => "Volume_Up".to_owned(),
        0xB0 => "Media_Next".to_owned(),
        0xB1 => "Media_Prev".to_owned(),
        0xB2 => "Media_Stop".to_owned(),
        0xB3 => "Media_Play_Pause".to_owned(),
        _ => match character_on(key) {
            Some(character) => character.to_lowercase().collect(),
            None => format!("vk{key:02X}"),
        },
    }
}

#[cfg(test)]
mod tests {
    //! Tests with invented keys.

    use super::*;

    /// A keyboard with a few keys.
    fn character_on(key: KeyCode) -> Option<char> {
        match key {
            0xBA => Some('Ü'),
            0xBC => Some(','),
            _ => None,
        }
    }

    /// Goes through keys. Those with a minus in front are let go.
    fn record(keys: &[i16]) -> (Recording, Vec<bool>) {
        let mut recording = Recording::new(character_on);
        let hidden = keys
            .iter()
            .map(|key| {
                let event = KeyEvent {
                    key: KeyCode::try_from(key.abs()).unwrap(),
                    is_extended: false,
                    is_down: *key > 0,
                };
                recording.take(event)
            })
            .collect();
        (recording, hidden)
    }

    /// Somebody who presses keys.
    mod given_a_recording {
        use super::*;

        #[test]
        fn when_a_key_is_pressed_while_others_are_held_then_all_of_them_count() {
            for (keys, expected) in [
                (vec![0xA4, 0xA0, 0x48, -0x48], "!+h"),
                (vec![0xA3, 0x5B, 0x70, -0x70], "^#F1"),
                (vec![0xA2, 0xA5, 0x51, -0x51], "<^>!q"),
                (vec![0xA5, 0xBA, -0xBA], "!ü"),
                (vec![0x1B, -0x1B], "Esc"),
                (vec![0x21, -0x21], "NumpadPgUp"),
                (vec![0xFF, -0xFF], "vkFF"),
            ] {
                assert_eq!(record(&keys).0.result(), Some(expected));
            }
        }

        #[test]
        fn when_a_held_key_is_let_go_first_then_it_does_not_count() {
            assert_eq!(record(&[0xA4, -0xA4, 0x48, -0x48]).0.result(), Some("h"));
        }

        #[test]
        fn when_the_last_key_is_still_down_then_the_recording_goes_on() {
            assert_eq!(record(&[0xA4, 0x48, 0x48, 0x48, -0xA4]).0.result(), None);
        }

        #[test]
        fn when_keys_go_down_then_no_program_hears_of_them_or_of_their_end() {
            assert_eq!(record(&[0xA4, 0x48, 0x48, -0x48, -0xA4]).1, [true; 5]);
        }

        #[test]
        fn when_a_key_was_down_before_then_the_others_hear_that_it_goes_up() {
            assert_eq!(record(&[-0x0D, 0xA4]).1, [false, true]);
        }
    }
}

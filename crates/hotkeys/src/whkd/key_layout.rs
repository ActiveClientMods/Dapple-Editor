//! What is on the keys of a keyboard.

/// Keys with a sign, and the numbers that Windows has for them. The sign depends on the keyboard: `oem_1` is `;`
/// in the United States and `ü` in Germany.
const SIGNS: [(&str, u8); 13] = [
    ("oem_1", 0xBA),
    ("oem_plus", 0xBB),
    ("oem_comma", 0xBC),
    ("oem_minus", 0xBD),
    ("oem_period", 0xBE),
    ("oem_2", 0xBF),
    ("oem_3", 0xC0),
    ("oem_4", 0xDB),
    ("oem_5", 0xDC),
    ("oem_6", 0xDD),
    ("oem_7", 0xDE),
    ("oem_8", 0xDF),
    ("oem_102", 0xE2),
];

/// A key that writes a character.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Key {
    /// Its name in `whkd`.
    name: String,
    /// Its number in Windows.
    code: u8,
    /// What it writes without Shift, if no key before it writes the same.
    character: Option<char>,
}

/// The characters on a keyboard. `whkd` names its keys by their place, and people by what is on them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyLayout {
    /// The keys with a sign, a letter or a digit.
    keys: Vec<Key>,
}

impl KeyLayout {
    /// Asks for the character on each key. The key is the number that Windows has for it.
    #[must_use]
    pub fn new(character_on: impl Fn(u8) -> Option<char>) -> Self {
        let plain = (b'0'..=b'9')
            .chain(b'A'..=b'Z')
            .map(|code| (char::from(code).to_lowercase().to_string(), code));
        let signs = SIGNS.iter().map(|(name, code)| ((*name).to_owned(), *code));
        let mut keys: Vec<Key> = Vec::new();
        for (name, code) in plain.chain(signs) {
            let character = character_on(code).and_then(|one| one.to_lowercase().next());
            let is_first = keys.iter().all(|key| key.character != character);
            keys.push(Key {
                name,
                code,
                character: character.filter(|_| is_first),
            });
        }
        Self { keys }
    }

    /// The key with this name in `whkd`, as a script writes it: the character on it, or its number.
    pub(super) fn key_named(&self, name: &str) -> Option<String> {
        let key = self.keys.iter().find(|key| key.name == name)?;
        // Letters and digits have the same names for everybody
        if name.len() == 1 {
            return Some(name.to_owned());
        }
        let sign = key.character.map(String::from);
        Some(sign.unwrap_or_else(|| format!("vk{:X}", key.code)))
    }

    /// The name in `whkd` for a key as a script writes it.
    pub(super) fn name_of(&self, key: &str) -> Option<&str> {
        let is_plain = key.len() == 1 && key.chars().all(|one| one.is_ascii_alphanumeric());
        let is_it = |one: &&Key| {
            if is_plain {
                one.name.eq_ignore_ascii_case(key)
            } else {
                one.character.is_some_and(|own| key.chars().eq([own]))
                    || format!("vk{:X}", one.code).eq_ignore_ascii_case(key)
            }
        };
        self.keys.iter().find(is_it).map(|one| one.name.as_str())
    }
}

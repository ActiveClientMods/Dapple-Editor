//! A combination of keys.

use crate::key_names::{find, shown, simple};

/// A key that is held while another one is pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// Ctrl.
    Ctrl,
    /// The Windows key.
    Win,
    /// Alt.
    Alt,
    /// Shift.
    Shift,
}

/// Which of two equal keys has to be held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// Any of them.
    Both,
    /// The left one.
    Left,
    /// The right one.
    Right,
}

/// A held key and its side.
pub type Modifier = (Kind, Side);

/// The signs that a script writes for held keys.
const SIGNS: [(char, Kind); 4] = [
    ('^', Kind::Ctrl),
    ('#', Kind::Win),
    ('!', Kind::Alt),
    ('+', Kind::Shift),
];

/// The held keys that make Alt Gr. Windows presses both of them.
pub const ALT_GR: [Modifier; 2] = [(Kind::Ctrl, Side::Left), (Kind::Alt, Side::Right)];

/// What makes a hotkey run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keys {
    /// Signs that say how `AutoHotkey` listens: `~`, `*` and `$`.
    pub(crate) options: String,
    /// The held keys, in the order of the script.
    pub(crate) modifiers: Vec<Modifier>,
    /// Another key that is held, as in `CapsLock & j`.
    pub(crate) held: Option<String>,
    /// The key that is pressed, as a script writes it.
    pub(crate) key: String,
    /// Whether it runs when the key is let go.
    pub(crate) is_up: bool,
}

impl Keys {
    /// Reads keys as a script writes them, for example `!+h`. Nothing means that this is no hotkey.
    #[must_use]
    pub fn from_script(text: &str) -> Option<Self> {
        let without_up = strip_up(text);
        let (text, is_up) = (without_up.unwrap_or(text), without_up.is_some());
        if let Some((held, key)) = text.split_once(" & ") {
            let start = held.len() - held.trim_start_matches(['~', '$']).len();
            let (options, held) = held.split_at(start);
            // The second key can have its own sign, which says nothing new
            let key = key.trim();
            let key = if key.chars().count() > 1 {
                key.trim_start_matches('~')
            } else {
                key
            };
            return Some(Self {
                options: options.to_owned(),
                modifiers: Vec::new(),
                held: Some(key_of_script(held.trim())?),
                key: key_of_script(key)?,
                is_up,
            });
        }

        let (mut options, mut modifiers) = (String::new(), Vec::new());
        let mut side = Side::Both;
        let mut rest = text;
        // The last character is always the key, also if it is one of the signs
        while let Some(sign) = rest.chars().next()
            && rest.len() > sign.len_utf8()
        {
            match sign {
                '~' | '*' | '$' => options.push(sign),
                '<' => side = Side::Left,
                '>' => side = Side::Right,
                _ => {
                    let Some((_, kind)) = SIGNS.iter().find(|(one, _)| *one == sign) else {
                        break;
                    };
                    modifiers.push((*kind, side));
                    side = Side::Both;
                }
            }
            rest = &rest[sign.len_utf8()..];
        }
        if side != Side::Both {
            return None;
        }
        Some(Self {
            options,
            modifiers,
            held: None,
            key: key_of_script(rest)?,
            is_up,
        })
    }

    /// Only one key, as a script writes it.
    pub(crate) fn single(key: &str) -> Self {
        Self {
            options: String::new(),
            modifiers: Vec::new(),
            held: None,
            key: key.to_owned(),
            is_up: false,
        }
    }

    /// Reads what somebody typed: words such as `Alt + Shift + H`, or the signs of a script.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when a word means no key, or when no key is pressed.
    pub fn from_typed(text: &str) -> Result<Self, KeysError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(KeysError::Empty);
        }
        if read_modifier(text)
            .is_some_and(|found| found.iter().all(|(_, side)| *side == Side::Both))
        {
            return Err(KeysError::OnlyHeld);
        }
        if let Some((held, key)) = text.split_once(" & ") {
            let read = |word: &str| {
                find(word.trim()).ok_or_else(|| KeysError::Unknown(word.trim().to_owned()))
            };
            return Ok(Self {
                options: String::new(),
                modifiers: Vec::new(),
                held: Some(read(held)?),
                key: read(key)?,
                is_up: false,
            });
        }
        // Only signs can't be read as words
        Self::from_words(text).or_else(|error| Self::from_script(text).ok_or(error))
    }

    /// Reads words with a plus between them.
    fn from_words(text: &str) -> Result<Self, KeysError> {
        let words = split_words(text);
        let Some((last, held)) = words.split_last() else {
            return Err(KeysError::Empty);
        };
        let mut modifiers = Vec::new();
        for word in held {
            for modifier in
                read_modifier(word).ok_or_else(|| KeysError::NotHeld((*word).to_owned()))?
            {
                if !modifiers.contains(&modifier) {
                    modifiers.push(modifier);
                }
            }
        }
        if read_modifier(last).is_some() {
            return Err(KeysError::OnlyHeld);
        }
        let key = find(last).ok_or_else(|| KeysError::Unknown((*last).to_owned()))?;
        // The usual order of scripts
        modifiers.sort_unstable();
        Ok(Self {
            options: String::new(),
            modifiers,
            held: None,
            key,
            is_up: false,
        })
    }

    /// The same keys, but `AutoHotkey` listens as it did for `other`.
    #[must_use]
    pub fn listening_like(self, other: &Self) -> Self {
        Self {
            options: if self.options.is_empty() {
                other.options.clone()
            } else {
                self.options
            },
            is_up: self.is_up || other.is_up,
            ..self
        }
    }

    /// The text for a script.
    #[must_use]
    pub fn to_script(&self) -> String {
        let mut text = self.options.clone();
        if let Some(held) = &self.held {
            text.push_str(&escape(held));
            text.push_str(" & ");
        }
        for (kind, side) in &self.modifiers {
            match side {
                Side::Both => {}
                Side::Left => text.push('<'),
                Side::Right => text.push('>'),
            }
            text.extend(
                SIGNS
                    .iter()
                    .filter(|(_, one)| one == kind)
                    .map(|(sign, _)| sign),
            );
        }
        text.push_str(&escape(&self.key));
        if self.is_up {
            text.push_str(" up");
        }
        text
    }

    /// The keys as people read them, one word for each.
    #[must_use]
    pub fn words(&self) -> Vec<String> {
        let mut modifiers = self.modifiers.clone();
        let mut words = Vec::new();
        if ALT_GR.iter().all(|one| modifiers.contains(one)) {
            modifiers.retain(|one| !ALT_GR.contains(one));
            words.push("Alt Gr".to_owned());
        }
        modifiers.sort_unstable();
        words.extend(modifiers.into_iter().map(show_modifier));
        words.extend(self.held.iter().map(|key| shown(key)));
        words.push(shown(&self.key));
        words
    }

    /// The keys as one text that [`Keys::from_typed`] understands.
    #[must_use]
    pub fn text(&self) -> String {
        let words = self.words();
        match (words.split_last(), &self.held) {
            (Some((last, others)), Some(_)) => format!("{} & {last}", others.join(" + ")),
            _ => words.join(" + "),
        }
    }

    /// Whether the key would do nothing else any more, for example a letter that nobody can write then.
    #[must_use]
    pub fn takes_a_character(&self) -> bool {
        let is_quiet = self.options.contains('~');
        let is_held =
            self.held.is_some() || self.modifiers.iter().any(|(kind, _)| *kind != Kind::Shift);
        !is_quiet && !is_held && (self.key.chars().count() == 1 || self.key == "Space")
    }

    /// Whether both are the same keys, and `AutoHotkey` listens in the same way.
    #[must_use]
    pub fn says_the_same(&self, other: &Self) -> bool {
        self.is_same_as(other) && self.options == other.options
    }

    /// Whether `AutoHotkey` refuses to have both in the same place. It tells the sides of held keys apart.
    #[must_use]
    pub fn is_same_as(&self, other: &Self) -> bool {
        let sorted = |keys: &Self| {
            let mut modifiers = keys.modifiers.clone();
            modifiers.sort_unstable();
            modifiers.dedup();
            modifiers
        };
        // "~" and "$" only say how it listens. With "*" it is another hotkey
        self.options.contains('*') == other.options.contains('*')
            && sorted(self) == sorted(other)
            && self.held.as_deref().map(simple_key) == other.held.as_deref().map(simple_key)
            && simple_key(&self.key) == simple_key(&other.key)
            && self.is_up == other.is_up
    }
}

/// Cuts off the word that makes a hotkey run when its key is let go.
fn strip_up(text: &str) -> Option<&str> {
    let (rest, last) = text.rsplit_once([' ', '\t'])?;
    let rest = rest.trim_end();
    (last.eq_ignore_ascii_case("up") && !rest.is_empty() && !rest.ends_with('&')).then_some(rest)
}

/// Reads a key in a script. A sign can have a backtick in front of it.
fn key_of_script(text: &str) -> Option<String> {
    let text = match text.strip_prefix('`') {
        Some(rest) if !rest.is_empty() => rest,
        _ => text,
    };
    // Names with spaces are only for people
    let name = find(text).filter(|_| !text.contains([' ', '\t']))?;
    // The way it was written stays, so that nothing changes by itself
    Some(if name.eq_ignore_ascii_case(text) {
        text.to_owned()
    } else {
        keep_spelling(text, name)
    })
}

/// Keeps another name of a key that `AutoHotkey` knows too, such as `Escape` for `Esc`.
fn keep_spelling(text: &str, name: String) -> String {
    const KNOWN: [&str; 6] = ["escape", "delete", "insert", "bs", "lcontrol", "rcontrol"];
    if KNOWN.contains(&text.to_lowercase().as_str()) || text.eq_ignore_ascii_case("control") {
        text.to_owned()
    } else {
        name
    }
}

/// A key in the form in which two names of the same one are equal.
fn simple_key(key: &str) -> String {
    find(key).map_or_else(|| simple(key), |name| simple(&name))
}

/// Writes a key so that a script can't take it for the start of a comment or an escape sign.
fn escape(key: &str) -> String {
    match key {
        ";" | "`" => format!("`{key}"),
        _ => key.to_owned(),
    }
}

/// Splits `Alt + H` at each plus, but not at one that is the key itself or belongs to its name.
fn split_words(text: &str) -> Vec<&str> {
    let own = text.strip_suffix('+').map(str::trim_end).and_then(|rest| {
        let numpad = rest.len().checked_sub("numpad".len());
        let is_numpad = |at: &usize| {
            rest.get(*at..)
                .is_some_and(|end| end.eq_ignore_ascii_case("numpad"))
        };
        match numpad.filter(is_numpad) {
            Some(at) => Some(at),
            None => rest.ends_with('+').then_some(text.len() - 1),
        }
    });
    let Some(own) = own else {
        return text.split('+').map(str::trim).collect();
    };
    let (start, last) = (text[..own].trim_end(), &text[own..]);
    let start = start
        .strip_suffix('+')
        .map(|start| start.split('+').map(str::trim));
    start.into_iter().flatten().chain([last]).collect()
}

/// Reads a word for a held key. Alt Gr stands for two.
fn read_modifier(word: &str) -> Option<Vec<Modifier>> {
    let word = simple(word);
    if word == "altgr" {
        return Some(ALT_GR.to_vec());
    }
    let (side, name) = [
        ("left", Side::Left),
        ("right", Side::Right),
        ("l", Side::Left),
        ("r", Side::Right),
    ]
    .into_iter()
    .find_map(|(start, side)| word.strip_prefix(start).map(|rest| (side, rest)))
    .unwrap_or((Side::Both, word.as_str()));
    let kind = match name {
        "ctrl" | "control" | "strg" => Kind::Ctrl,
        "win" | "windows" | "super" => Kind::Win,
        "alt" => Kind::Alt,
        "shift" => Kind::Shift,
        _ => return None,
    };
    Some(vec![(kind, side)])
}

/// How people read a held key.
fn show_modifier((kind, side): Modifier) -> String {
    let name = match kind {
        Kind::Ctrl => "Ctrl",
        Kind::Win => "Win",
        Kind::Alt => "Alt",
        Kind::Shift => "Shift",
    };
    match side {
        Side::Both => name.to_owned(),
        Side::Left => format!("Left {name}"),
        Side::Right => format!("Right {name}"),
    }
}

/// Why something typed means no keys.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum KeysError {
    /// Nothing was typed.
    #[error("Write the keys, for example Alt + H.")]
    Empty,
    /// There is no key with this name.
    #[error("There is no key \"{0}\". Write it like Alt + Shift + H, or record it.")]
    Unknown(String),
    /// Only Ctrl, Alt, Shift and Win can be held.
    #[error("\"{0}\" can't be held here. Use Ctrl, Alt, Shift or Win, and the other key last.")]
    NotHeld(String),
    /// The last word is a held key.
    #[error("Another key is missing after Ctrl, Alt, Shift or Win.")]
    OnlyHeld,
    /// `whkd` has no name for this key.
    #[error("whkd doesn't know \"{0}\". Use another key, or a script of AutoHotkey.")]
    NotInWhkd(String),
}

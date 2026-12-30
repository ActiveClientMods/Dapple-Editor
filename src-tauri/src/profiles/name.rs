//! The name of a profile, and of the file that holds it.

use std::fmt::Write;

/// The ending of the files.
const ENDING: &str = ".json";

/// How long a name can be. A longer one would not fit into the window.
const LONGEST: usize = 60;

/// Characters that no file of Windows can have in its name, and the one that marks a replaced character.
const REPLACED: &str = "<>:\"/\\|?*%";

/// Names that Windows keeps for devices, also with an ending.
const DEVICES: [&str; 4] = ["con", "prn", "aux", "nul"];

/// Names of devices that a digit follows.
const NUMBERED_DEVICES: [&str; 2] = ["com", "lpt"];

/// Checks a name that the user wrote, and removes spaces around it.
///
/// # Errors
///
/// Fails with a sentence for the user that says what is wrong with it.
pub fn check(text: &str) -> Result<&str, &'static str> {
    let name = text.trim();
    if name.is_empty() {
        return Err("Write a name first.");
    }
    if name.chars().count() > LONGEST {
        return Err("The name is too long. Use at most 60 characters.");
    }
    if name.chars().any(char::is_control) {
        return Err("The name has a character that nobody can see. Write it by hand.");
    }
    Ok(name)
}

/// Whether two names are the same. Windows doesn't tell upper and lower case apart, so profiles don't either.
pub fn is_same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

/// The name of the file for a profile. What a file can't have in its name is written as `%` and two digits.
pub fn to_file(name: &str) -> String {
    let is_device = is_device(name);
    let mut file = String::new();
    for (position, character) in name.chars().enumerate() {
        let is_replaced = REPLACED.contains(character) || (position == 0 && is_device);
        if is_replaced {
            // Writing to a text can't fail
            let _ = write!(file, "%{:02x}", u32::from(character));
        } else {
            file.push(character);
        }
    }
    file + ENDING
}

/// The name of the profile in a file, or nothing if it is no file with a profile. People can put files there
/// themselves, so it has to get along with every name.
pub fn from_file(file: &str) -> Option<String> {
    let end = file.len().checked_sub(ENDING.len())?;
    let (name, ending) = (file.get(..end)?, file.get(end..)?);
    if name.trim().is_empty() || !ending.eq_ignore_ascii_case(ENDING) {
        return None;
    }
    let mut parts = name.split('%');
    let mut read = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let character = part
            .get(..2)
            .and_then(|digits| u8::from_str_radix(digits, 16).ok())
            .filter(|code| code.is_ascii_graphic());
        if let Some(code) = character {
            read.push(char::from(code));
            read.push_str(part.get(2..).unwrap_or_default());
        } else {
            read.push('%');
            read.push_str(part);
        }
    }
    Some(read)
}

/// Whether Windows would take the name for a device. Only the part before the first dot counts for that.
fn is_device(name: &str) -> bool {
    let start = name.split('.').next().unwrap_or_default();
    let start = start.trim_end().to_lowercase();
    let is_numbered = NUMBERED_DEVICES.iter().any(|device| {
        start
            .strip_prefix(device)
            .is_some_and(|rest| rest.chars().count() == 1 && rest.chars().all(char::is_numeric))
    });
    is_numbered || DEVICES.contains(&start.as_str())
}

#[cfg(test)]
mod tests {
    //! Tests which names are allowed and how their files are called.

    use super::*;

    /// Names that a user writes.
    mod given_a_written_name {
        use super::*;

        #[test]
        fn when_it_is_checked_then_only_the_spaces_around_it_go() {
            assert_eq!(check("  My work  "), Ok("My work"));
        }

        #[test]
        fn when_it_is_empty_too_long_or_invisible_then_the_reason_is_told() {
            assert!(check("  ").unwrap_err().contains("Write a name"));
            assert!(check(&"a".repeat(61)).unwrap_err().contains("too long"));
            assert!(check("a\u{7}b").unwrap_err().contains("nobody can see"));
            assert!(check(&"ä".repeat(60)).is_ok());
        }
    }

    /// Names of profiles that become names of files.
    mod given_any_name {
        use super::*;

        #[test]
        fn when_it_is_usual_then_the_file_is_called_the_same() {
            assert_eq!(to_file("My work 2"), "My work 2.json");
        }

        #[test]
        fn when_windows_would_refuse_it_then_the_file_has_another_name_and_leads_back() {
            for name in [
                "a/b", "a:b", "50%", "%41", "..", "con", "Con.fig", "COM1", "nul ", "ä?", ".",
            ] {
                let file = to_file(name);
                assert!(!file.contains(['/', ':', '?']), "{file}");
                assert_eq!(from_file(&file).as_deref(), Some(name), "{file}");
            }
            assert_eq!(to_file("con"), "%63on.json");
            assert_eq!(to_file("console"), "console.json");
        }
    }

    /// Files that somebody put into the folder.
    mod given_a_file {
        use super::*;

        #[test]
        fn when_its_name_is_unusual_then_it_is_still_readable() {
            assert_eq!(from_file("100%.JSON").as_deref(), Some("100%"));
            assert_eq!(from_file("%zz%ä.json").as_deref(), Some("%zz%ä"));
            assert_eq!(from_file("%0a.json").as_deref(), Some("%0a"));
        }

        #[test]
        fn when_it_is_no_settings_file_then_it_is_no_profile() {
            for file in ["a.json.tmp", "notes.txt", ".json", "", "ä"] {
                assert_eq!(from_file(file), None, "{file}");
            }
        }
    }
}

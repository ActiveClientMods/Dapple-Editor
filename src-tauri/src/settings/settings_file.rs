//! What the window shows of a settings file.

use std::path::Path;

use document::Document;
use serde::Serialize;
use ts_rs::TS;

/// A settings file, as the window shows it.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SettingsFile {
    /// Where it is.
    path: String,
    /// Its text. Bytes that are no text are replaced by a mark.
    text: String,
    /// Why it can't be edited, if that is so.
    mistake: Option<Mistake>,
}

/// Something in a file that has to be corrected in a text editor.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Mistake {
    /// A sentence for the user that says what is wrong and what to do.
    message: String,
    /// The line, counted from 1.
    line: Option<usize>,
}

impl SettingsFile {
    /// Reads the content of the file at `path`.
    pub fn new(path: &Path, content: &[u8]) -> Self {
        let path = path.display().to_string();
        match Document::from_bytes(content) {
            Ok(document) => Self {
                path,
                text: document.text().to_owned(),
                mistake: None,
            },
            Err(error) => Self {
                path,
                text: String::from_utf8_lossy(content).into_owned(),
                mistake: Some(Mistake {
                    message: error.to_string(),
                    line: error.line(),
                }),
            },
        }
    }

    /// The line that has to be corrected.
    pub fn line_of_mistake(&self) -> Option<usize> {
        self.mistake.as_ref().and_then(|mistake| mistake.line)
    }

    /// The text of the file.
    #[cfg(test)]
    pub fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
mod tests {
    //! Tests what the window shows of files with mistakes.

    use super::*;

    /// A file that can't be edited.
    mod given_a_file_with_a_mistake {
        use super::*;

        #[test]
        fn when_a_comma_is_missing_then_the_text_and_the_line_are_shown() {
            let text = "{\n  \"a\": 1\n  \"b\": 2\n}";
            let file = SettingsFile::new(Path::new("a.json"), text.as_bytes());
            assert_eq!(file.text(), text);
            assert_eq!(file.line_of_mistake(), Some(2));
        }

        #[test]
        fn when_it_is_not_utf_8_then_the_readable_part_is_shown() {
            let file = SettingsFile::new(Path::new("a.json"), b"{\n\"a\": \"\xe9\"}");
            assert_eq!(file.text(), "{\n\"a\": \"\u{fffd}\"}");
            assert_eq!(file.line_of_mistake(), Some(2));
        }

        #[test]
        fn when_it_is_empty_then_there_is_no_line() {
            let file = SettingsFile::new(Path::new("a.json"), b"");
            assert!(file.mistake.is_some());
            assert_eq!(file.line_of_mistake(), None);
        }
    }
}

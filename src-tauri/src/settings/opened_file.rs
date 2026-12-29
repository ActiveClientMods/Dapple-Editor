//! The file that is open, with the changes that are not saved yet.

use std::path::{Path, PathBuf};

use document::{Document, Draft};

use super::settings_file::SettingsFile;

/// The sentence for a file with something other than settings.
const NO_SETTINGS: &str = "The file holds no settings. They have to be inside of { }. Correct it in a text editor and open the file again.";

/// A file that was read.
pub struct OpenedFile {
    /// Where it is.
    path: PathBuf,
    /// What is in it.
    state: State,
}

/// What can be done with the file.
enum State {
    /// It can be edited.
    Editable(Box<Draft>),
    /// It has to be corrected first. This is what the window shows.
    Broken(SettingsFile),
}

impl OpenedFile {
    /// Reads the content of the file at `path`.
    pub fn new(path: &Path, content: &[u8]) -> Self {
        let broken =
            |message, line| State::Broken(SettingsFile::broken(path, content, message, line));
        let state = match Document::from_bytes(content) {
            Ok(document) if document.value().is_object() => {
                State::Editable(Box::new(Draft::new(document)))
            }
            Ok(_) => broken(NO_SETTINGS.to_owned(), None),
            Err(error) => broken(error.to_string(), error.line()),
        };
        Self {
            path: path.to_owned(),
            state,
        }
    }

    /// Where it is.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The settings with their changes, unless the file has to be corrected first.
    pub fn draft(&mut self) -> Option<&mut Draft> {
        match &mut self.state {
            State::Editable(draft) => Some(draft),
            State::Broken(_) => None,
        }
    }

    /// What the window shows.
    pub fn view(&self) -> SettingsFile {
        match &self.state {
            State::Editable(draft) => SettingsFile::editable(&self.path, draft),
            State::Broken(view) => view.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    //! Tests what the window shows of files with mistakes.

    use super::*;
    use crate::settings::settings_file::Content;

    /// The line and the message of a file that can't be edited.
    fn mistake(content: &[u8]) -> (Option<usize>, String, String) {
        let view = OpenedFile::new(Path::new("a.json"), content).view();
        match view.content {
            Content::Broken { message, line } => (line, message, view.text),
            Content::Editable { .. } => (None, "no mistake".to_owned(), view.text),
        }
    }

    /// A file that can't be edited.
    mod given_a_file_with_a_mistake {
        use super::*;

        #[test]
        fn when_a_comma_is_missing_then_the_text_and_the_line_are_shown() {
            let text = "{\n  \"a\": 1\n  \"b\": 2\n}";
            let (line, _, shown) = mistake(text.as_bytes());
            assert_eq!((line, shown.as_str()), (Some(2), text));
        }

        #[test]
        fn when_it_is_not_utf_8_then_the_readable_part_is_shown() {
            let (line, _, shown) = mistake(b"{\n\"a\": \"\xe9\"}");
            assert_eq!((line, shown.as_str()), (Some(2), "{\n\"a\": \"\u{fffd}\"}"));
        }

        #[test]
        fn when_it_is_empty_or_holds_a_list_then_the_message_says_what_is_missing() {
            assert!(mistake(b"").1.contains("empty"));
            assert_eq!(mistake(b"[1]").1, NO_SETTINGS);
        }
    }
}

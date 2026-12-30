//! The file that is open, with the changes that are not saved yet.

use std::path::{Path, PathBuf};

use document::{Change, Document, Draft};
use serde_json::Value;

use super::settings_file::SettingsFile;

/// The sentence for a file with something other than settings.
const NO_SETTINGS: &str = "The file holds no settings. They have to be inside of { }. Correct it in a text editor and open the file again.";

/// A file that was read.
pub struct OpenedFile {
    /// Where it is, and its content on the disk.
    file: saving::OpenedFile,
    /// What is in it.
    state: State,
}

/// What can be done with the file.
enum State {
    /// It can be edited.
    Editable(Box<Draft>),
    /// It has to be corrected first.
    Broken(Mistake),
}

impl OpenedFile {
    /// Reads the content of a file.
    pub fn new(file: saving::OpenedFile) -> Self {
        let state = match read(&file) {
            Ok(document) => State::Editable(Box::new(Draft::new(document))),
            Err(mistake) => State::Broken(mistake),
        };
        Self { file, state }
    }

    /// Reads a newer version of a file and makes the changes in it once more. Also returns those that
    /// don't fit any more.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the newer version has to be corrected first.
    pub fn with_changes_of(
        draft: &Draft,
        newer: saving::OpenedFile,
    ) -> Result<(Self, Vec<Change>), String> {
        let document = read(&newer).map_err(|mistake| {
            let reason = mistake.message;
            format!("Your changes can't be added to the file on the disk. {reason}")
        })?;
        let rebased = draft.rebase(document);
        let state = State::Editable(Box::new(rebased.draft));
        Ok((Self { file: newer, state }, rebased.lost))
    }

    /// Where it is.
    pub fn path(&self) -> &Path {
        self.file.path()
    }

    /// The file as it was read.
    pub fn file(&self) -> &saving::OpenedFile {
        &self.file
    }

    /// The settings as they are on the disk, unless the file has to be corrected first.
    pub fn settings_on_disk(&self) -> Option<Value> {
        match &self.state {
            State::Editable(draft) => Some(draft.original().value()),
            State::Broken(_) => None,
        }
    }

    /// The settings with their changes, unless the file has to be corrected first.
    pub fn draft(&mut self) -> Option<&mut Draft> {
        match &mut self.state {
            State::Editable(draft) => Some(draft),
            State::Broken(_) => None,
        }
    }

    /// Where it is, and the settings on the disk and with their changes, unless the file has to be corrected
    /// first.
    pub fn versions(&mut self) -> Option<(PathBuf, Value, Value)> {
        let path = self.path().to_owned();
        let draft = self.draft()?;
        Some((path, draft.original().value(), draft.document().value()))
    }

    /// What the window shows.
    pub fn view(&self) -> SettingsFile {
        match &self.state {
            State::Editable(draft) => SettingsFile::editable(self.path(), draft),
            State::Broken(Mistake { message, line }) => {
                SettingsFile::broken(self.path(), self.file.content(), message.clone(), *line)
            }
        }
    }
}

/// Why a file can't be edited.
struct Mistake {
    /// A sentence for the user that says what is wrong and what to do.
    message: String,
    /// The line, counted from 1.
    line: Option<usize>,
}

/// Reads the settings in a file.
fn read(file: &saving::OpenedFile) -> Result<Document, Mistake> {
    let document = Document::from_bytes(file.content()).map_err(|error| Mistake {
        message: error.to_string(),
        line: error.line(),
    })?;
    if document.value().is_object() {
        Ok(document)
    } else {
        Err(Mistake {
            message: NO_SETTINGS.to_owned(),
            line: None,
        })
    }
}

#[cfg(test)]
mod tests {
    //! Tests what the window shows of files with mistakes.

    use saving::{Backups, SafeSave, WindowsFiles};
    use tempfile::tempdir;

    use super::*;
    use crate::settings::settings_file::Content;

    /// The line, the message and the text of a file that can't be edited.
    fn mistake(content: &[u8]) -> (Option<usize>, String, String) {
        let folder = tempdir().unwrap();
        let path = folder.path().join("a.json");
        std::fs::write(&path, content).unwrap();
        let backups = Backups::new(&WindowsFiles, folder.path().to_owned());
        let file = SafeSave::new(&WindowsFiles, &backups).open(&path).unwrap();
        let view = OpenedFile::new(file).view();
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

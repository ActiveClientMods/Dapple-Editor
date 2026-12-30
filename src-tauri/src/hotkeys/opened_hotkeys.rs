//! The file that is open, with the changes that are not saved yet.

use std::path::Path;

use hotkeys::{Draft, HotkeyText, KeyLayout, OpenError, Program};

use super::hotkey_file::HotkeyFile;

/// A file with hotkeys that was read.
pub struct OpenedHotkeys {
    /// Where it is, and its content on the disk.
    file: saving::OpenedFile,
    /// Its hotkeys with their changes, or why Dapple can't edit it.
    draft: Result<Box<Draft>, OpenError>,
}

impl OpenedHotkeys {
    /// Reads the content of a file. `layout` says what is on the keys of the keyboard.
    pub fn new(file: saving::OpenedFile, layout: &KeyLayout) -> Self {
        let draft = read(&file, layout).map(|text| Box::new(Draft::new(text)));
        Self { file, draft }
    }

    /// Reads a newer version of a file and makes the changes in it once more. Also returns the keys of those
    /// that don't fit any more.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when Dapple can't edit the newer version.
    pub fn with_changes_of(
        draft: &Draft,
        newer: saving::OpenedFile,
        layout: &KeyLayout,
    ) -> Result<(Self, Vec<String>), String> {
        let text = read(&newer, layout).map_err(|reason| {
            format!("Your changes can't be added to the file on the disk. {reason}")
        })?;
        let (draft, lost) = draft.rebase(text);
        let opened = Self {
            file: newer,
            draft: Ok(Box::new(draft)),
        };
        Ok((opened, lost))
    }

    /// Where it is.
    pub fn path(&self) -> &Path {
        self.file.path()
    }

    /// The program that it is for.
    pub fn program(&self) -> Program {
        Program::of(self.path())
    }

    /// The file as it was read.
    pub fn file(&self) -> &saving::OpenedFile {
        &self.file
    }

    /// The hotkeys with their changes, unless Dapple can't edit the file.
    pub fn draft(&mut self) -> Option<&mut Draft> {
        self.draft.as_deref_mut().ok()
    }

    /// What the window shows.
    pub fn view(&self) -> HotkeyFile {
        match &self.draft {
            Ok(draft) => HotkeyFile::editable(self.path(), draft),
            Err(reason) => HotkeyFile::broken(self.path(), self.file.content(), reason),
        }
    }
}

/// Reads the hotkeys in a file.
fn read(file: &saving::OpenedFile, layout: &KeyLayout) -> Result<HotkeyText, OpenError> {
    HotkeyText::from_bytes(Program::of(file.path()), file.content(), layout)
}

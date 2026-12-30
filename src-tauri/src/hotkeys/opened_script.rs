//! The script that is open, with the changes that are not saved yet.

use std::path::Path;

use hotkeys::{Draft, OpenError, Script};

use super::hotkey_file::HotkeyFile;

/// A script that was read.
pub struct OpenedScript {
    /// Where it is, and its content on the disk.
    file: saving::OpenedFile,
    /// Its hotkeys with their changes, or why Dapple can't edit it.
    draft: Result<Box<Draft>, OpenError>,
}

impl OpenedScript {
    /// Reads the content of a file.
    pub fn new(file: saving::OpenedFile) -> Self {
        let draft = Script::from_bytes(file.content()).map(|script| Box::new(Draft::new(script)));
        Self { file, draft }
    }

    /// Reads a newer version of a script and makes the changes in it once more. Also returns the keys of those
    /// that don't fit any more.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when Dapple can't edit the newer version.
    pub fn with_changes_of(
        draft: &Draft,
        newer: saving::OpenedFile,
    ) -> Result<(Self, Vec<String>), String> {
        let script = Script::from_bytes(newer.content()).map_err(|reason| {
            format!("Your changes can't be added to the script on the disk. {reason}")
        })?;
        let (draft, lost) = draft.rebase(script);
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

    /// The file as it was read.
    pub fn file(&self) -> &saving::OpenedFile {
        &self.file
    }

    /// The hotkeys with their changes, unless Dapple can't edit the script.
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

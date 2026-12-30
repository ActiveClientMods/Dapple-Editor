//! A file with changes that are not saved yet.

use similar::{Algorithm, DiffOp, capture_diff_slices};

use crate::edit::{Edit, EditError, HotkeyId};
use crate::hotkey::{Action, Hotkey};
use crate::hotkey_text::HotkeyText;

/// A file as it is on the disk, with the changes on top of it.
#[derive(Debug, Clone)]
pub struct Draft {
    /// The file on the disk.
    original: HotkeyText,
    /// The file with all changes.
    current: HotkeyText,
    /// The changes, each with the file from before.
    done: Vec<(HotkeyText, Edit)>,
    /// Changes that were taken back, each with the file after it. The last one comes back first.
    undone: Vec<(HotkeyText, Edit)>,
}

/// What differs from the file on the disk.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Edited {
    /// The keys of the hotkeys that are new, different or gone, as people read them.
    pub keys: Vec<String>,
    /// The positions of those that are new or different.
    pub positions: Vec<usize>,
}

impl Draft {
    /// Starts without a change.
    #[must_use]
    pub fn new(file: impl Into<HotkeyText>) -> Self {
        let file = file.into();
        Self {
            current: file.clone(),
            original: file,
            done: Vec::new(),
            undone: Vec::new(),
        }
    }

    /// The file on the disk.
    #[must_use]
    pub fn original(&self) -> &HotkeyText {
        &self.original
    }

    /// The file with all changes.
    #[must_use]
    pub fn current(&self) -> &HotkeyText {
        &self.current
    }

    /// Makes a change.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when it isn't possible. Nothing is changed then.
    pub fn apply(&mut self, edit: Edit) -> Result<(), EditError> {
        let changed = self.current.apply(&edit)?;
        if changed.text() != self.current.text() {
            let before = std::mem::replace(&mut self.current, changed);
            self.done.push((before, edit));
            self.undone.clear();
        }
        Ok(())
    }

    /// Takes the last change back, if there is one.
    pub fn undo(&mut self) {
        if let Some((before, edit)) = self.done.pop() {
            let after = std::mem::replace(&mut self.current, before);
            self.undone.push((after, edit));
        }
    }

    /// Brings the last undone change back, if there is one.
    pub fn redo(&mut self) {
        if let Some((after, edit)) = self.undone.pop() {
            let before = std::mem::replace(&mut self.current, after);
            self.done.push((before, edit));
        }
    }

    /// Whether there is a change to take back.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    /// Whether there is an undone change to bring back.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    /// Whether the text differs from the one on the disk.
    #[must_use]
    pub fn is_changed(&self) -> bool {
        self.original.text() != self.current.text()
    }

    /// Finds the hotkeys that differ.
    #[must_use]
    pub fn edited(&self) -> Edited {
        let (before, after) = (parts(&self.original), parts(&self.current));
        let mut edited = Edited::default();
        for step in capture_diff_slices(Algorithm::Myers, &before, &after) {
            if matches!(step, DiffOp::Equal { .. }) {
                continue;
            }
            let (old, new) = (step.old_range(), step.new_range());
            let gone = old.clone().skip(new.len());
            let keys_of = |file: &HotkeyText, index: usize| file.hotkeys()[index].keys.text();
            edited
                .keys
                .extend(new.clone().map(|index| keys_of(&self.current, index)));
            edited
                .keys
                .extend(gone.map(|index| keys_of(&self.original, index)));
            edited.positions.extend(new);
        }
        edited
    }

    /// Makes the changes once more in a newer version of the file. Also returns the keys of those that don't
    /// fit any more.
    #[must_use]
    pub fn rebase(&self, newer: impl Into<HotkeyText>) -> (Self, Vec<String>) {
        let mut draft = Self::new(newer);
        let mut lost = Vec::new();
        for (before, edit) in &self.done {
            if draft.apply(edit.clone()).is_err() {
                lost.push(keys_of(before, edit));
            }
        }
        (draft, lost)
    }
}

/// What tells two hotkeys apart.
type Part<'file> = (String, &'file Action, &'file Option<String>);

/// All hotkeys of a file in a form that can be compared.
fn parts(file: &HotkeyText) -> Vec<Part<'_>> {
    let part = |hotkey: &'_ Hotkey| hotkey.keys.to_script();
    file.hotkeys()
        .iter()
        .map(|one| (part(one), &one.action, &one.condition))
        .collect()
}

/// The keys that a change is about, as people read them.
fn keys_of(file: &HotkeyText, edit: &Edit) -> String {
    match edit {
        Edit::Add { keys, .. } => keys.clone(),
        Edit::SetKeys { hotkey, .. } | Edit::SetAction { hotkey, .. } | Edit::Remove { hotkey } => {
            let HotkeyId { index, keys } = hotkey;
            let found = file.hotkeys().get(*index);
            found.map_or_else(|| keys.clone(), |hotkey| hotkey.keys.text())
        }
    }
}

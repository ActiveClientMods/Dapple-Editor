//! A file with changes that are not saved yet.

use similar::{Algorithm, DiffOp, capture_diff_slices};

use crate::edit::{Edit, EditError, HotkeyId};
use crate::hotkey::Action;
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
        let ((before, old_places), (after, places)) = (parts(&self.original), parts(&self.current));
        let name = |file: &HotkeyText, part: &Part, place: Option<usize>| {
            place.map_or_else(
                || first_line(&part.0),
                |index| file.hotkeys()[index].keys.text(),
            )
        };
        let mut steps = capture_diff_slices(Algorithm::Myers, &before, &after);
        steps.retain(|step| !matches!(step, DiffOp::Equal { .. }));
        let new: Vec<&Part> = steps
            .iter()
            .flat_map(|step| &after[step.new_range()])
            .collect();
        // A hotkey that only moved is gone in one place and new in another one
        let is_moved = |old: &Part| new.iter().any(|one| (&one.0, one.2) == (&old.0, old.2));

        let mut edited = Edited::default();
        for step in &steps {
            for index in step.new_range() {
                edited
                    .keys
                    .push(name(&self.current, &after[index], places[index]));
                edited.positions.extend(places[index]);
            }
            for index in step.old_range().skip(step.new_range().len()) {
                if !is_moved(&before[index]) {
                    edited
                        .keys
                        .push(name(&self.original, &before[index], old_places[index]));
                }
            }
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

/// What tells two hotkeys apart: the keys, what they do, and when. Lines that can't be read only have a text.
type Part<'file> = (String, Option<&'file Action>, Option<&'file String>);

/// All hotkeys of a file and all lines that can't be read, in their order and in a form that can be compared. Also
/// the position of each hotkey.
fn parts(file: &HotkeyText) -> (Vec<Part<'_>>, Vec<Option<usize>>) {
    let hotkeys = file.hotkeys().iter().enumerate().map(|(index, one)| {
        let part = (
            one.keys.to_script(),
            Some(&one.action),
            one.condition.as_ref(),
        );
        (*one.lines.start(), part, Some(index))
    });
    let broken = file.broken().iter();
    let broken = broken.map(|one| (*one.lines.start(), (one.text.clone(), None, None), None));
    let mut all: Vec<_> = hotkeys.chain(broken).collect();
    all.sort_by_key(|(line, ..)| *line);
    all.into_iter().map(|(_, part, at)| (part, at)).unzip()
}

/// The first line of a text.
fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().to_owned()
}

/// The keys that a change is about, as people read them.
fn keys_of(file: &HotkeyText, edit: &Edit) -> String {
    match edit {
        Edit::Add { keys, .. } => keys.clone(),
        Edit::Correct { broken, .. } => first_line(&broken.text),
        Edit::SetKeys { hotkey, .. } | Edit::SetAction { hotkey, .. } | Edit::Remove { hotkey } => {
            let HotkeyId { index, keys } = hotkey;
            let found = file.hotkeys().get(*index);
            found.map_or_else(|| keys.clone(), |hotkey| hotkey.keys.text())
        }
    }
}

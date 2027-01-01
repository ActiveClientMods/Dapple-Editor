//! The changes that are not saved yet.

use crate::change::{Change, find_changes};
use crate::document::Document;
use crate::edit::{Edit, EditError};
use crate::guard::{self, Refused};
use crate::rebase::{Rebased, rebase};
use crate::render::render;
use crate::tree::{NoSuchPlace, Tree};

/// A document with the changes a person made to it, and the way back.
///
/// The text is always worked out from the original and the wanted values. So a value that is set
/// back to what it was looks exactly like before, and the order of the changes doesn't matter.
#[derive(Debug, Clone)]
pub struct Draft {
    /// The document as it was opened.
    original: Document,
    /// The state that is shown now.
    current: State,
    /// Earlier states, the latest one at the end.
    earlier: Vec<State>,
    /// States that were undone, the next one to bring back at the end.
    undone: Vec<State>,
}

/// The wanted values and their text.
#[derive(Debug, Clone)]
struct State {
    /// The edit that led to it. The first state has none.
    edit: Option<Edit>,
    /// The wanted values.
    tree: Tree,
    /// The text for them.
    document: Document,
}

impl Draft {
    /// Starts without any change.
    #[must_use]
    pub fn new(original: Document) -> Self {
        let current = State {
            edit: None,
            tree: Tree::from_node(original.root()),
            document: original.clone(),
        };
        Self {
            original,
            current,
            earlier: Vec::new(),
            undone: Vec::new(),
        }
    }

    /// The document as it was opened.
    #[must_use]
    pub fn original(&self) -> &Document {
        &self.original
    }

    /// The document with all changes.
    #[must_use]
    pub fn document(&self) -> &Document {
        &self.current.document
    }

    /// Whether the text differs from the original.
    #[must_use]
    pub fn is_changed(&self) -> bool {
        self.current.document.text() != self.original.text()
    }

    /// What differs from the original.
    #[must_use]
    pub fn changes(&self) -> Vec<Change> {
        find_changes(&self.original.value(), &self.document().value())
    }

    /// All edits that are not undone, in their order.
    pub(crate) fn edits(&self) -> impl Iterator<Item = &Edit> {
        self.earlier
            .iter()
            .chain([&self.current])
            .filter_map(|state| state.edit.as_ref())
    }

    /// Makes the same changes in a newer version of the file, as far as nobody else changed the same
    /// places. Each of them can be undone there.
    #[must_use]
    pub fn rebase(&self, newer: Document) -> Rebased {
        rebase(self, newer)
    }

    /// Makes a change. One that changes nothing leaves no step to undo.
    ///
    /// # Errors
    ///
    /// Fails when the place doesn't exist, or when the change can't be written without touching
    /// something else. The draft then stays as it was.
    pub fn apply(&mut self, edit: Edit) -> Result<(), EditError> {
        let path = edit.path().clone();
        let mut tree = self.current.tree.clone();
        let changed = match edit.clone() {
            Edit::Set { path, value } => tree.set(path.steps(), value),
            Edit::Insert { path, value } => tree.insert(path.steps(), value),
            Edit::Remove { path } => tree.remove(path.steps(), self.original.root()),
            Edit::Restore { path } => tree.restore(path.steps(), self.original.root()),
        };
        if changed == Err(NoSuchPlace) {
            return Err(EditError::NoSuchPlace { path });
        }

        tree.recall(Some(self.original.root()), self.original.root());
        let document = render(&self.original, &tree)
            .map_err(|_| Refused)
            .and_then(|rendering| guard::apply(&self.original, &tree, rendering))
            .map_err(|Refused| EditError::TouchesMore { path })?;
        if document.text() != self.current.document.text() {
            let state = State {
                edit: Some(edit),
                tree,
                document,
            };
            let earlier = std::mem::replace(&mut self.current, state);
            self.earlier.push(earlier);
            self.undone.clear();
        }
        Ok(())
    }

    /// Whether there is a change to take back.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.earlier.is_empty()
    }

    /// Whether there is an undone change to bring back.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    /// Takes the last change back. Does nothing if there is none.
    pub fn undo(&mut self) {
        if let Some(state) = self.earlier.pop() {
            self.undone
                .push(std::mem::replace(&mut self.current, state));
        }
    }

    /// Brings the last undone change back. Does nothing if there is none.
    pub fn redo(&mut self) {
        if let Some(state) = self.undone.pop() {
            self.earlier
                .push(std::mem::replace(&mut self.current, state));
        }
    }
}

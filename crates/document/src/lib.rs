//! Changes single values in a JSON file and keeps the rest of its text.
//!
//! [`Document`] is the text of a file as it was opened. [`Draft`] adds the changes a person makes.
//! Its text is always worked out from the original, so whatever nobody edited stays the same byte
//! for byte: comments, order, indentation, line endings and unknown names.
//!
//! This crate knows nothing about komorebi, about files on disk or about the window.

mod change;
mod container;
mod depth;
mod document;
mod draft;
mod edit;
mod guard;
mod layout;
mod new_value;
mod node;
mod path;
mod rebase;
mod render;
mod restore;
mod splice;
mod tree;
mod trivia;
mod write;

pub use change::{Change, find_changes};
pub use document::{Document, DocumentError};
pub use draft::Draft;
pub use edit::{Edit, EditError};
pub use path::{Step, ValuePath};
pub use rebase::Rebased;

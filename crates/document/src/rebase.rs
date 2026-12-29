//! Moves changes to a newer version of the same file.

use serde_json::Value;

use crate::change::Change;
use crate::document::Document;
use crate::draft::Draft;
use crate::path::{Step, ValuePath};

/// Changes on top of a newer version of the file.
#[derive(Debug, Clone)]
pub struct Rebased {
    /// The newer version with every change that still fits.
    pub draft: Draft,
    /// The changes that don't fit any more, as somebody else changed the same place.
    pub lost: Vec<Change>,
}

/// Makes all edits of `draft` again in `newer`.
///
/// An edit fits if nobody touched its place. Inside of a list, positions could mean something else
/// now. So there the whole list has to be as before.
pub fn rebase(draft: &Draft, newer: Document) -> Rebased {
    let (old, new) = (draft.original().value(), newer.value());
    let mut touched: Vec<&[Step]> = draft
        .edits()
        .map(|edit| anchor(edit.path()))
        .filter(|place| find(&old, place) != find(&new, place))
        .collect();

    let mut moved = Draft::new(newer);
    for edit in draft.edits() {
        let place = anchor(edit.path());
        let fits = !touched.iter().any(|other| belong_together(place, other));
        if fits && moved.apply(edit.clone()).is_err() {
            touched.push(place);
        }
    }
    let lost = draft
        .changes()
        .into_iter()
        .filter(|change| {
            let steps = change.path.steps();
            let is_there_anyway = find(&new, steps) == change.after.as_ref();
            !is_there_anyway && touched.iter().any(|place| belong_together(steps, place))
        })
        .collect();
    Rebased { draft: moved, lost }
}

/// The outermost list on the way, or the whole way without one.
fn anchor(path: &ValuePath) -> &[Step] {
    let steps = path.steps();
    let end = steps
        .iter()
        .position(|step| matches!(step, Step::Index(_)))
        .unwrap_or(steps.len());
    &steps[..end]
}

/// Whether one of the places is inside of the other one, or both are the same.
fn belong_together(one: &[Step], other: &[Step]) -> bool {
    one.starts_with(other) || other.starts_with(one)
}

/// Follows a way that has no positions in lists.
fn find<'value>(value: &'value Value, steps: &[Step]) -> Option<&'value Value> {
    steps.iter().try_fold(value, |value, step| match step {
        Step::Name(name) => value.get(name),
        Step::Index(index) => value.get(index),
    })
}

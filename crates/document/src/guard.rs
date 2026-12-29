//! Checks a changed text before anyone gets to see it.
//!
//! The text edits are supposed to be right. This check doesn't rely on that: it reads the new text
//! from scratch and compares it with what was wanted. A mistake in the edits then refuses the
//! change instead of damaging the file.

use crate::document::Document;
use crate::render::Rendering;
use crate::splice;
use crate::tree::Tree;

/// The new text would have lost or changed something that nobody edited.
#[derive(Debug, PartialEq, Eq)]
pub struct Refused;

/// Applies a rendering and makes sure that the result holds exactly the wanted values and all
/// comments that stood outside of removed values.
pub fn apply(
    original: &Document,
    wanted: &Tree,
    rendering: Rendering,
) -> Result<Document, Refused> {
    let kept_comments: Vec<_> = original
        .comments()
        .iter()
        .filter(|comment| {
            let is_inside = |value: &std::ops::Range<usize>| {
                value.start <= comment.start && comment.end <= value.end
            };
            !rendering.dropped.iter().any(is_inside)
        })
        .map(|comment| &original.text()[comment.clone()])
        .collect();

    let text = splice::apply(original.text(), rendering.splices).map_err(|_| Refused)?;
    let changed = original.with_text(text).map_err(|_| Refused)?;

    let changed_comments = changed
        .comments()
        .iter()
        .map(|comment| &changed.text()[comment.clone()]);
    if changed.value() == wanted.to_value() && changed_comments.eq(kept_comments) {
        Ok(changed)
    } else {
        Err(Refused)
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::{Refused, apply};
    use crate::document::Document;
    use crate::render::Rendering;
    use crate::splice::Splice;
    use crate::tree::Tree;

    /// Applies one wrong edit to a text that should stay as it is.
    fn apply_wrongly(range: Range<usize>, text: &str) -> Result<(), Refused> {
        let original = Document::from_bytes(b"{ \"a\": 1, /* why */ \"b\": 2 }").unwrap();
        let wanted = Tree::from_node(original.root());
        let rendering = Rendering {
            splices: vec![Splice {
                range,
                text: text.to_owned(),
            }],
            dropped: Vec::new(),
        };
        apply(&original, &wanted, rendering).map(|_| ())
    }

    #[test]
    fn given_an_edit_that_changes_another_value_when_it_is_applied_then_it_is_refused() {
        assert_eq!(apply_wrongly(7..8, "3"), Err(Refused));
    }

    #[test]
    fn given_an_edit_that_loses_a_comment_when_it_is_applied_then_it_is_refused() {
        assert_eq!(apply_wrongly(10..19, ""), Err(Refused));
    }

    #[test]
    fn given_an_edit_that_breaks_the_text_when_it_is_applied_then_it_is_refused() {
        assert_eq!(apply_wrongly(8..9, ""), Err(Refused));
    }

    #[test]
    fn given_an_edit_that_changes_nothing_important_when_it_is_applied_then_it_is_accepted() {
        assert_eq!(apply_wrongly(1..2, "  "), Ok(()));
    }
}

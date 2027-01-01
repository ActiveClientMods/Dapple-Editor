//! Replaces pieces of a text.

use std::ops::Range;

/// A piece of the original text and what stands there instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Splice {
    /// The piece to replace. An empty range only inserts.
    pub range: Range<usize>,
    /// The new text. An empty text only removes.
    pub text: String,
    /// The comments in the new text. They were copied from the original.
    pub comments: Vec<String>,
}

/// Two splices want to change the same piece of text.
#[derive(Debug, PartialEq, Eq)]
pub struct Overlap;

/// Applies all splices. Everything outside of them is copied unchanged.
///
/// Several insertions at the same place keep their order.
pub fn apply(original: &str, mut splices: Vec<Splice>) -> Result<String, Overlap> {
    splices.sort_by_key(|splice| (splice.range.start, splice.range.end));
    let mut text = String::with_capacity(original.len());
    let mut copied = 0;
    for splice in splices {
        if splice.range.start < copied {
            return Err(Overlap);
        }
        text.push_str(&original[copied..splice.range.start]);
        text.push_str(&splice.text);
        copied = splice.range.end;
    }
    text.push_str(&original[copied..]);
    Ok(text)
}

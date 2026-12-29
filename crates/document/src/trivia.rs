//! Reads what stands between the values of a text: spaces, line ends, comments and commas.

use std::ops::Range;

/// The kinds of text between two values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceKind {
    /// Spaces and tabs.
    Space,
    /// One line end, `\n`, `\r\n` or `\r`.
    LineEnd,
    /// One comment. The line end after a `//` comment is a piece of its own.
    Comment,
    /// One comma.
    Comma,
}

/// A piece of text between two values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// What it is.
    pub kind: PieceKind,
    /// Where it stands.
    pub range: Range<usize>,
}

/// Splits the text between two values into its pieces.
///
/// The range must not contain a value. The parser has already checked the text, so a comment is
/// always complete.
pub fn pieces(text: &str, range: Range<usize>) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut start = range.start;
    while start < range.end {
        let (kind, length) = first_piece(&text[start..range.end]);
        pieces.push(Piece {
            kind,
            range: start..start + length,
        });
        start += length;
    }
    pieces
}

/// The kind and length of the piece at the start of a text that isn't empty.
fn first_piece(rest: &str) -> (PieceKind, usize) {
    if rest.starts_with(',') {
        (PieceKind::Comma, 1)
    } else if rest.starts_with("\r\n") {
        (PieceKind::LineEnd, 2)
    } else if rest.starts_with(is_line_end) {
        (PieceKind::LineEnd, 1)
    } else if rest.starts_with("//") {
        (
            PieceKind::Comment,
            rest.find(is_line_end).unwrap_or(rest.len()),
        )
    } else if let Some(comment) = rest.strip_prefix("/*") {
        let end = comment.find("*/").map_or(rest.len(), |end| end + 4);
        (PieceKind::Comment, end)
    } else {
        let end = rest
            .char_indices()
            .skip(1)
            .find(|(_, character)| matches!(character, ',' | '/') || is_line_end(*character));
        (PieceKind::Space, end.map_or(rest.len(), |(end, _)| end))
    }
}

/// Whether a character ends a line. `\r\n` consists of two of them.
pub fn is_line_end(character: char) -> bool {
    matches!(character, '\n' | '\r')
}

/// Whether a character is a space or a tab.
pub fn is_space(character: char) -> bool {
    matches!(character, ' ' | '\t')
}

/// Where the line of a place starts.
pub fn line_start(text: &str, place: usize) -> usize {
    text[..place].rfind(is_line_end).map_or(0, |end| end + 1)
}

/// The spaces and tabs at the start of the line of a place.
pub fn indentation(text: &str, place: usize) -> &str {
    let line = &text[line_start(text, place)..];
    &line[..line
        .find(|character| !is_space(character))
        .unwrap_or(line.len())]
}

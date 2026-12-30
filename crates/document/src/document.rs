//! The text of a settings file, read but not changed.

use std::ops::Range;

use jsonc_parser::common::Ranged;
use jsonc_parser::{CollectOptions, CommentCollectionStrategy, ParseOptions, parse_to_ast};
use serde_json::Value;

use crate::depth::find_too_deep;
use crate::node::Node;
use crate::path::ValuePath;

/// The mark that some editors put at the start of a UTF-8 file.
const BYTE_ORDER_MARK: &str = "\u{feff}";

/// The text of a JSON file. Comments and a comma after the last value are allowed.
#[derive(Debug, Clone)]
pub struct Document {
    /// Whether the file started with a byte order mark. The text doesn't contain it.
    has_byte_order_mark: bool,
    /// The text of the file.
    text: String,
    /// The values in the text.
    root: Node,
    /// Where the comments stand, from top to bottom.
    comments: Vec<Range<usize>>,
}

impl Document {
    /// Reads the content of a file.
    ///
    /// # Errors
    ///
    /// Fails when the content isn't UTF-8 or isn't valid JSON. The error names the place.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DocumentError> {
        let text = std::str::from_utf8(bytes).map_err(|error| DocumentError::NotUtf8 {
            line: line_at(bytes, error.valid_up_to()),
        })?;
        let (has_byte_order_mark, text) = match text.strip_prefix(BYTE_ORDER_MARK) {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        Self::parse(has_byte_order_mark, text.to_owned())
    }

    /// Reads a text that no longer contains its byte order mark.
    fn parse(has_byte_order_mark: bool, text: String) -> Result<Self, DocumentError> {
        if let Some(place) = find_too_deep(&text) {
            let line = line_at(text.as_bytes(), place);
            return Err(DocumentError::TooDeep { line });
        }
        let collect = CollectOptions {
            comments: CommentCollectionStrategy::Separate,
            tokens: false,
        };
        let parsed = parse_to_ast(&text, &collect, &parse_options()).map_err(|error| {
            DocumentError::Syntax {
                line: error.line_display(),
                column: error.column_display(),
                reason: error.kind().to_string(),
            }
        })?;
        let value = parsed.value.ok_or(DocumentError::Empty)?;
        let root = Node::from_ast(&value).map_err(|range| DocumentError::NumberTooLarge {
            line: line_at(text.as_bytes(), range.start),
        })?;
        let comments = parsed.comments.iter().flat_map(|comments| {
            comments.all_comments().iter().map(|comment| {
                let range = comment.range();
                range.start..range.end
            })
        });
        let comments = comments.collect();
        Ok(Self {
            has_byte_order_mark,
            text,
            root,
            comments,
        })
    }

    /// Reads a changed text of the same file.
    pub(crate) fn with_text(&self, text: String) -> Result<Self, DocumentError> {
        Self::parse(self.has_byte_order_mark, text)
    }

    /// The content of the file, exactly as it is written to disk.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mark = if self.has_byte_order_mark {
            BYTE_ORDER_MARK
        } else {
            ""
        };
        [mark, &self.text].concat().into_bytes()
    }

    /// The text without a byte order mark.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the file starts with a byte order mark, which not every program can read.
    #[must_use]
    pub fn has_byte_order_mark(&self) -> bool {
        self.has_byte_order_mark
    }

    /// All values of the file. Of a name that occurs twice, the last one counts.
    #[must_use]
    pub fn value(&self) -> Value {
        self.root.to_value()
    }

    /// The line where a value starts, counted from 1. If it has a name, that is where the name stands. For
    /// a way that leads nowhere, it is the line of the last value on it that is there.
    #[must_use]
    pub fn line_of(&self, path: &ValuePath) -> usize {
        let mut node = &self.root;
        let mut place = node.range.start;
        for step in path.steps() {
            let Some((start, next)) = node.child(step) else {
                break;
            };
            (place, node) = (start, next);
        }
        line_at(self.text.as_bytes(), place)
    }

    /// The values with their places.
    pub(crate) fn root(&self) -> &Node {
        &self.root
    }

    /// The places of the comments, from top to bottom.
    pub(crate) fn comments(&self) -> &[Range<usize>] {
        &self.comments
    }
}

/// Why the content of a file can't be shown and edited.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DocumentError {
    /// The file holds bytes that are not UTF-8.
    #[error(
        "The file can't be read from line {line} on, as it isn't saved as UTF-8. Save it as UTF-8 in a text editor and open it again."
    )]
    NotUtf8 {
        /// The line with the first byte that can't be read, counted from 1.
        line: usize,
    },
    /// The file holds no value at all.
    #[error("The file is empty. Write at least {{}} into it and open it again.")]
    Empty,
    /// The text breaks the rules of JSON.
    #[error(
        "The file has a mistake in line {line}, column {column}: {reason}. Correct it in a text editor and open the file again."
    )]
    Syntax {
        /// The line of the mistake, counted from 1.
        line: usize,
        /// The character in the line, counted from 1.
        column: usize,
        /// What is wrong, in the words of the parser.
        reason: String,
    },
    /// Too many lists and groups are inside of each other.
    #[error(
        "Line {line} has more lists and groups inside of each other than settings ever need, so the file isn't read. Correct it in a text editor and open the file again."
    )]
    TooDeep {
        /// The line of the first bracket that is too deep, counted from 1.
        line: usize,
    },
    /// A number has more digits or a larger exponent than programs can work with.
    #[error(
        "The number in line {line} is too large to be read. Correct it in a text editor and open the file again."
    )]
    NumberTooLarge {
        /// The line of the number, counted from 1.
        line: usize,
    },
}

impl DocumentError {
    /// The line with the mistake, counted from 1. An empty file has none.
    #[must_use]
    pub fn line(&self) -> Option<usize> {
        match self {
            Self::Empty => None,
            Self::NotUtf8 { line }
            | Self::Syntax { line, .. }
            | Self::TooDeep { line }
            | Self::NumberTooLarge { line } => Some(*line),
        }
    }
}

/// Allows JSON with comments and trailing commas, and none of the other extensions of the parser.
fn parse_options() -> ParseOptions {
    ParseOptions {
        allow_comments: true,
        allow_trailing_commas: true,
        allow_loose_object_property_names: false,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
        allow_bare_decimal_point_numbers: false,
        allow_non_finite_numbers: false,
        allow_extended_string_escapes: false,
    }
}

/// The line of a byte, counted from 1.
fn line_at(bytes: &[u8], offset: usize) -> usize {
    1 + bytes[..offset]
        .iter()
        .filter(|byte| **byte == b'\n')
        .count()
}

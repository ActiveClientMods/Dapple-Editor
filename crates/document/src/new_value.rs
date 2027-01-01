//! Values that the original doesn't have at their place, as far as they are already written.

use serde_json::Value;

/// A value to be written.
#[derive(Debug, Clone)]
pub enum NewValue {
    /// A text, number, yes or no, or `null`.
    Scalar(Value),
    /// A list.
    Array(Vec<NewValue>),
    /// An object.
    Object(Vec<(String, NewValue)>),
    /// A value of the original that stands somewhere else now.
    Copy(Copy),
}

/// The text of an original value that stands somewhere else now, with the changes inside of it.
#[derive(Debug, Clone)]
pub struct Copy {
    /// The text.
    pub text: String,
    /// The comments in the text, from top to bottom.
    pub comments: Vec<String>,
    /// Whether it is an object or a list that isn't empty.
    pub holds_values: bool,
}

impl NewValue {
    /// The comments that it brings with it, from top to bottom.
    pub fn comments(&self) -> Vec<String> {
        match self {
            Self::Scalar(_) => Vec::new(),
            Self::Array(elements) => elements.iter().flat_map(Self::comments).collect(),
            Self::Object(properties) => properties
                .iter()
                .flat_map(|(_, value)| value.comments())
                .collect(),
            Self::Copy(copy) => copy.comments.clone(),
        }
    }

    /// Whether it is an object or a list that isn't empty.
    pub fn holds_values(&self) -> bool {
        match self {
            Self::Scalar(_) => false,
            Self::Array(elements) => !elements.is_empty(),
            Self::Object(properties) => !properties.is_empty(),
            Self::Copy(copy) => copy.holds_values,
        }
    }
}

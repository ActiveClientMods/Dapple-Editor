//! Names a place in a document.

use std::fmt;

/// One step from a value to a value inside it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Step {
    /// The value with this name in an object.
    Name(String),
    /// The element at this position in a list, counted from 0.
    Index(usize),
}

impl From<&str> for Step {
    /// Takes the text as a name in an object.
    fn from(name: &str) -> Self {
        Self::Name(name.to_owned())
    }
}

impl From<usize> for Step {
    /// Takes the number as a position in a list.
    fn from(index: usize) -> Self {
        Self::Index(index)
    }
}

/// The way from the outermost value to one inside it. An empty path means the outermost value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ValuePath(Vec<Step>);

impl ValuePath {
    /// Creates a path from its steps, from the outside in.
    #[must_use]
    pub fn new(steps: Vec<Step>) -> Self {
        Self(steps)
    }

    /// The steps from the outside in.
    #[must_use]
    pub fn steps(&self) -> &[Step] {
        &self.0
    }
}

impl fmt::Display for ValuePath {
    /// Writes the path as people know it from code, for example `monitors[0].workspaces[1].name`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (position, step) in self.0.iter().enumerate() {
            match step {
                Step::Name(name) if position == 0 => formatter.write_str(name)?,
                Step::Name(name) => write!(formatter, ".{name}")?,
                Step::Index(index) => write!(formatter, "[{index}]")?,
            }
        }
        Ok(())
    }
}

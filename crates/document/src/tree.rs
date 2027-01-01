//! The values a person wants, with a memory of where they were in the original.

use serde_json::Value;

use crate::node::{Node, NodeKind};
use crate::path::Step;

/// A wanted value.
#[derive(Debug, Clone)]
pub enum Tree {
    /// A text, number, yes or no, or `null`.
    Scalar(Value),
    /// A list.
    Array(Vec<Element>),
    /// An object. Every name occurs once.
    Object(Vec<(String, Tree)>),
}

/// An element of a wanted list.
#[derive(Debug, Clone)]
pub struct Element {
    /// The position in the original list. `None` for an element that was added.
    ///
    /// Without it, nobody could tell which one of several similar rules was removed, and the
    /// comments of the wrong one would go.
    pub origin: Option<usize>,
    /// The value of the element.
    pub value: Tree,
}

/// A path didn't lead to a place where the change is possible.
#[derive(Debug, PartialEq, Eq)]
pub struct NoSuchPlace;

impl Tree {
    /// The values of the original, unchanged.
    pub fn from_node(node: &Node) -> Self {
        match &node.kind {
            NodeKind::Scalar(value) => Self::Scalar(value.clone()),
            NodeKind::Array(elements) => Self::Array(
                elements
                    .iter()
                    .enumerate()
                    .map(|(index, element)| Element {
                        origin: Some(index),
                        value: Self::from_node(element),
                    })
                    .collect(),
            ),
            NodeKind::Object(properties) => {
                let mut tree = Vec::with_capacity(properties.len());
                for property in properties {
                    put(&mut tree, &property.name, Self::from_node(&property.value));
                }
                Self::Object(tree)
            }
        }
    }

    /// A new value for a place. Elements at the same position as before count as the same elements.
    fn from_value(value: Value, previous: Option<&Self>) -> Self {
        match value {
            Value::Array(values) => {
                let previous = match previous {
                    Some(Self::Array(elements)) => elements.as_slice(),
                    _ => &[],
                };
                let elements = values.into_iter().enumerate().map(|(index, value)| {
                    let before = previous.get(index);
                    Element {
                        origin: before.and_then(|element| element.origin),
                        value: Self::from_value(value, before.map(|element| &element.value)),
                    }
                });
                Self::Array(elements.collect())
            }
            Value::Object(values) => Self::Object(
                values
                    .into_iter()
                    .map(|(name, value)| {
                        let before = previous.and_then(|tree| tree.property(&name));
                        let value = Self::from_value(value, before);
                        (name, value)
                    })
                    .collect(),
            ),
            scalar => Self::Scalar(scalar),
        }
    }

    /// The value without its memory of the original.
    pub fn to_value(&self) -> Value {
        match self {
            Self::Scalar(value) => value.clone(),
            Self::Array(elements) => elements
                .iter()
                .map(|element| element.value.to_value())
                .collect(),
            Self::Object(properties) => Value::Object(
                properties
                    .iter()
                    .map(|(name, value)| (name.clone(), value.to_value()))
                    .collect(),
            ),
        }
    }

    /// The value with this name.
    pub fn property(&self, name: &str) -> Option<&Self> {
        match self {
            Self::Object(properties) => properties
                .iter()
                .find(|(other, _)| other == name)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// Gives a place a new value and creates the objects that are missing on the way.
    pub fn set(&mut self, steps: &[Step], value: Value) -> Result<(), NoSuchPlace> {
        self.replace(steps, |previous| Self::from_value(value, Some(previous)))
    }

    /// Makes a place as it is in the original, with the memory of where everything was.
    pub fn restore(&mut self, steps: &[Step], original: &Node) -> Result<(), NoSuchPlace> {
        let Some(node) = original.find(steps) else {
            return self.remove_beside(steps, Some(original), |_, node, step| {
                node.child(step).map(|(_, child)| child)
            });
        };
        if let Some((Step::Index(index), list)) = steps.split_last() {
            let mut around = self;
            for step in list {
                around = around.child_mut(step)?;
            }
            around.element_mut(*index)?.origin = Some(*index);
            around.element_mut(*index)?.value = Self::from_node(node);
            return Ok(());
        }
        self.replace(steps, |_| Self::from_node(node))
    }

    /// Remembers where values were that are as in the original again.
    ///
    /// They are shown with their original text. Without the memory of it, the next change next to
    /// them would take away that text and its comments.
    pub fn recall(&mut self, original: &Node) {
        if self.to_value() == original.to_value() {
            *self = Self::from_node(original);
            return;
        }
        match self {
            Self::Scalar(_) => {}
            Self::Array(elements) => {
                for element in elements {
                    let origin = element.origin.and_then(|origin| original.element(origin));
                    if let Some(node) = origin {
                        element.value.recall(node);
                    }
                }
            }
            Self::Object(properties) => {
                for (name, value) in properties {
                    if let Some(node) = original.property(name) {
                        value.recall(node);
                    }
                }
            }
        }
    }

    /// Replaces a place and creates the objects that are missing on the way.
    fn replace(
        &mut self,
        steps: &[Step],
        replacement: impl FnOnce(&Self) -> Self,
    ) -> Result<(), NoSuchPlace> {
        let Some((step, rest)) = steps.split_first() else {
            *self = replacement(self);
            return Ok(());
        };
        match step {
            Step::Index(index) => self.element_mut(*index)?.value.replace(rest, replacement),
            Step::Name(name) => {
                // komorebi reads null like a missing setting
                if matches!(self, Self::Scalar(Value::Null)) {
                    *self = Self::Object(Vec::new());
                }
                let Self::Object(properties) = self else {
                    return Err(NoSuchPlace);
                };
                if let Some((_, child)) = properties.iter_mut().find(|(other, _)| other == name) {
                    return child.replace(rest, replacement);
                }
                let mut child = Self::Scalar(Value::Null);
                child.replace(rest, replacement)?;
                properties.push((name.clone(), child));
                Ok(())
            }
        }
    }

    /// Adds an element to a list. The last step is its position.
    pub fn insert(&mut self, steps: &[Step], value: Value) -> Result<(), NoSuchPlace> {
        match (self, steps) {
            (Self::Array(elements), [Step::Index(index)]) if *index <= elements.len() => {
                let value = Self::from_value(value, None);
                elements.insert(
                    *index,
                    Element {
                        origin: None,
                        value,
                    },
                );
                Ok(())
            }
            (tree, [step, rest @ ..]) if !rest.is_empty() => {
                tree.child_mut(step)?.insert(rest, value)
            }
            _ => Err(NoSuchPlace),
        }
    }

    /// Removes a value.
    ///
    /// An object that becomes empty this way goes too if the original doesn't have it. Otherwise
    /// setting `border_colours.single` and taking it back would leave an empty `border_colours`.
    pub fn remove(&mut self, steps: &[Step], original: Option<&Node>) -> Result<(), NoSuchPlace> {
        self.remove_beside(steps, original, Self::original_child)
    }

    /// Removes a value like [`Self::remove`]. `child_of` finds the place in the original that
    /// belongs to a step: by where an element came from, or by its position when it is restored.
    fn remove_beside(
        &mut self,
        steps: &[Step],
        original: Option<&Node>,
        child_of: for<'node> fn(&Self, &'node Node, &Step) -> Option<&'node Node>,
    ) -> Result<(), NoSuchPlace> {
        match (self, steps) {
            (Self::Array(elements), [Step::Index(index)]) if *index < elements.len() => {
                elements.remove(*index);
                Ok(())
            }
            (Self::Object(properties), [Step::Name(name)]) => {
                let position = properties.iter().position(|(other, _)| other == name);
                properties.remove(position.ok_or(NoSuchPlace)?);
                Ok(())
            }
            (tree, [step, rest @ ..]) if !rest.is_empty() => {
                let original = original.and_then(|node| child_of(tree, node, step));
                let child = tree.child_mut(step)?;
                child.remove_beside(rest, original, child_of)?;
                if matches!(child, Self::Object(properties) if properties.is_empty()) {
                    tree.settle_empty_child(step, original);
                }
                Ok(())
            }
            _ => Err(NoSuchPlace),
        }
    }

    /// Brings back what the original has in place of an object that has just become empty.
    fn settle_empty_child(&mut self, step: &Step, original: Option<&Node>) {
        match (self, step, original) {
            (Self::Object(properties), Step::Name(name), None) => {
                properties.retain(|(other, _)| other != name);
            }
            (Self::Object(properties), Step::Name(name), Some(node))
                if !matches!(node.kind, NodeKind::Object(_)) =>
            {
                put(properties, name, Self::from_node(node));
            }
            _ => {}
        }
    }

    /// The place in the original that belongs to a child of this value.
    fn original_child<'node>(&self, original: &'node Node, step: &Step) -> Option<&'node Node> {
        match (self, step) {
            (Self::Object(_), Step::Name(name)) => original.property(name),
            (Self::Array(elements), Step::Index(index)) => {
                original.element(elements.get(*index)?.origin?)
            }
            _ => None,
        }
    }

    /// The value one step further in, to be changed.
    fn child_mut(&mut self, step: &Step) -> Result<&mut Self, NoSuchPlace> {
        match (self, step) {
            (Self::Object(properties), Step::Name(name)) => properties
                .iter_mut()
                .find(|(other, _)| other == name)
                .map(|(_, value)| value)
                .ok_or(NoSuchPlace),
            (tree, Step::Index(index)) => {
                tree.element_mut(*index).map(|element| &mut element.value)
            }
            _ => Err(NoSuchPlace),
        }
    }

    /// The element at this position, to be changed.
    fn element_mut(&mut self, index: usize) -> Result<&mut Element, NoSuchPlace> {
        match self {
            Self::Array(elements) => elements.get_mut(index).ok_or(NoSuchPlace),
            _ => Err(NoSuchPlace),
        }
    }
}

/// Gives a name its value, in its old place if it is already there.
fn put(properties: &mut Vec<(String, Tree)>, name: &str, value: Tree) {
    match properties.iter_mut().find(|(other, _)| other == name) {
        Some((_, old)) => *old = value,
        None => properties.push((name.to_owned(), value)),
    }
}

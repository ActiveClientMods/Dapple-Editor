//! The values a person wants, with a memory of where they were in the original.

use serde_json::Value;

use crate::node::{Node, NodeKind};
use crate::path::Step;

/// A wanted value.
#[derive(Debug, Clone)]
pub struct Tree {
    /// The place in the original that it was restored from. `None` if that is the place that
    /// belongs to it anyway, or if it was never restored.
    ///
    /// An element can take the place of another one. A part of it that is restored then comes from
    /// the other one, and so do its comments.
    pub restored_from: Option<Vec<Step>>,
    /// The value itself.
    pub kind: TreeKind,
}

/// The kinds of wanted values.
#[derive(Debug, Clone)]
pub enum TreeKind {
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

impl From<TreeKind> for Tree {
    /// A value that was never restored.
    fn from(kind: TreeKind) -> Self {
        Self {
            restored_from: None,
            kind,
        }
    }
}

impl Tree {
    /// The values of the original, unchanged.
    pub fn from_node(node: &Node) -> Self {
        let kind = match &node.kind {
            NodeKind::Scalar(value) => TreeKind::Scalar(value.clone()),
            NodeKind::Array(elements) => TreeKind::Array(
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
                TreeKind::Object(tree)
            }
        };
        kind.into()
    }

    /// A new value for a place. Elements at the same position as before count as the same elements.
    fn from_value(value: Value, previous: Option<&Self>) -> Self {
        let kind = match value {
            Value::Array(values) => {
                let previous = match previous.map(|tree| &tree.kind) {
                    Some(TreeKind::Array(elements)) => elements.as_slice(),
                    _ => &[],
                };
                let elements = values.into_iter().enumerate().map(|(index, value)| {
                    let before = previous.get(index);
                    Element {
                        origin: before.and_then(|element| element.origin),
                        value: Self::from_value(value, before.map(|element| &element.value)),
                    }
                });
                TreeKind::Array(elements.collect())
            }
            Value::Object(values) => TreeKind::Object(
                values
                    .into_iter()
                    .map(|(name, value)| {
                        let before = previous.and_then(|tree| tree.property(&name));
                        let value = Self::from_value(value, before);
                        (name, value)
                    })
                    .collect(),
            ),
            scalar => TreeKind::Scalar(scalar),
        };
        Self {
            restored_from: previous.and_then(|tree| tree.restored_from.clone()),
            kind,
        }
    }

    /// The value without its memory of the original.
    pub fn to_value(&self) -> Value {
        match &self.kind {
            TreeKind::Scalar(value) => value.clone(),
            TreeKind::Array(elements) => elements
                .iter()
                .map(|element| element.value.to_value())
                .collect(),
            TreeKind::Object(properties) => Value::Object(
                properties
                    .iter()
                    .map(|(name, value)| (name.clone(), value.to_value()))
                    .collect(),
            ),
        }
    }

    /// Whether it is an object or a list that isn't empty.
    pub fn holds_values(&self) -> bool {
        match &self.kind {
            TreeKind::Scalar(_) => false,
            TreeKind::Array(elements) => !elements.is_empty(),
            TreeKind::Object(properties) => !properties.is_empty(),
        }
    }

    /// The original value that it was restored from, if that isn't the one at its place.
    pub fn source<'node>(&self, root: &'node Node) -> Option<&'node Node> {
        root.find(self.restored_from.as_ref()?)
    }

    /// The list or object around [`Self::source`].
    pub fn source_parent<'node>(&self, root: &'node Node) -> Option<&'node Node> {
        let (_, parent) = self.restored_from.as_ref()?.split_last()?;
        root.find(parent)
    }

    /// The value with this name.
    pub fn property(&self, name: &str) -> Option<&Self> {
        match &self.kind {
            TreeKind::Object(properties) => properties
                .iter()
                .find(|(other, _)| other == name)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// The value one step further in.
    pub fn child(&self, step: &Step) -> Option<&Self> {
        match (&self.kind, step) {
            (_, Step::Name(name)) => self.property(name),
            (TreeKind::Array(elements), Step::Index(index)) => {
                elements.get(*index).map(|element| &element.value)
            }
            _ => None,
        }
    }

    /// Gives a place a new value and creates the objects that are missing on the way.
    pub fn set(&mut self, steps: &[Step], value: Value) -> Result<(), NoSuchPlace> {
        self.replace(steps, |previous| Self::from_value(value, Some(previous)))
    }

    /// Replaces a place and creates the objects that are missing on the way.
    pub fn replace(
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
                if matches!(self.kind, TreeKind::Scalar(Value::Null)) {
                    self.kind = TreeKind::Object(Vec::new());
                }
                let TreeKind::Object(properties) = &mut self.kind else {
                    return Err(NoSuchPlace);
                };
                if let Some((_, child)) = properties.iter_mut().find(|(other, _)| other == name) {
                    return child.replace(rest, replacement);
                }
                let mut child = Self::from(TreeKind::Scalar(Value::Null));
                child.replace(rest, replacement)?;
                properties.push((name.clone(), child));
                Ok(())
            }
        }
    }

    /// Adds an element to a list. The last step is its position.
    pub fn insert(&mut self, steps: &[Step], value: Value) -> Result<(), NoSuchPlace> {
        match steps {
            [Step::Index(index)] => match &mut self.kind {
                TreeKind::Array(elements) if *index <= elements.len() => {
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
                _ => Err(NoSuchPlace),
            },
            [step, rest @ ..] if !rest.is_empty() => self.child_mut(step)?.insert(rest, value),
            _ => Err(NoSuchPlace),
        }
    }

    /// Removes a value.
    ///
    /// An object that becomes empty this way goes too if the original doesn't have it. Otherwise
    /// setting `border_colours.single` and taking it back would leave an empty `border_colours`.
    pub fn remove(&mut self, steps: &[Step], root: &Node) -> Result<(), NoSuchPlace> {
        self.remove_beside(steps, Some(root), &|tree, node, step| {
            tree.original_child(node, step, root)
        })
    }

    /// Removes a value like [`Self::remove`]. `child_of` finds the place in the original that
    /// belongs to a step: by where a value came from, or by its position when it is restored.
    pub fn remove_beside<'node>(
        &mut self,
        steps: &[Step],
        original: Option<&'node Node>,
        child_of: &dyn Fn(&Self, &'node Node, &Step) -> Option<&'node Node>,
    ) -> Result<(), NoSuchPlace> {
        let (step, rest) = steps.split_first().ok_or(NoSuchPlace)?;
        if rest.is_empty() {
            return self.remove_child(step);
        }
        let original = original.and_then(|node| child_of(self, node, step));
        let child = self.child_mut(step)?;
        child.remove_beside(rest, original, child_of)?;
        if matches!(&child.kind, TreeKind::Object(properties) if properties.is_empty()) {
            self.settle_empty_child(step, original);
        }
        Ok(())
    }

    /// Removes a value directly inside of this one.
    fn remove_child(&mut self, step: &Step) -> Result<(), NoSuchPlace> {
        match (&mut self.kind, step) {
            (TreeKind::Array(elements), Step::Index(index)) if *index < elements.len() => {
                elements.remove(*index);
                Ok(())
            }
            (TreeKind::Object(properties), Step::Name(name)) => {
                let position = properties.iter().position(|(other, _)| other == name);
                properties.remove(position.ok_or(NoSuchPlace)?);
                Ok(())
            }
            _ => Err(NoSuchPlace),
        }
    }

    /// Brings back what the original has in place of an object that has just become empty.
    fn settle_empty_child(&mut self, step: &Step, original: Option<&Node>) {
        match (&mut self.kind, step, original) {
            (TreeKind::Object(properties), Step::Name(name), None) => {
                properties.retain(|(other, _)| other != name);
            }
            (TreeKind::Object(properties), Step::Name(name), Some(node))
                if !matches!(node.kind, NodeKind::Object(_)) =>
            {
                put(properties, name, Self::from_node(node));
            }
            _ => {}
        }
    }

    /// The place in the original that belongs to a child of this value, if `original` belongs to
    /// this value. A child that isn't there any more still has one.
    pub fn original_child<'node>(
        &self,
        original: &'node Node,
        step: &Step,
        root: &'node Node,
    ) -> Option<&'node Node> {
        let source = self.child(step).and_then(|child| child.source(root));
        source.or_else(|| match (&self.kind, step) {
            (TreeKind::Array(elements), Step::Index(index)) => {
                original.element(elements.get(*index)?.origin?)
            }
            (_, Step::Name(name)) => original.property(name),
            _ => None,
        })
    }

    /// The value one step further in, to be changed.
    pub fn child_mut(&mut self, step: &Step) -> Result<&mut Self, NoSuchPlace> {
        match (&mut self.kind, step) {
            (TreeKind::Object(properties), Step::Name(name)) => properties
                .iter_mut()
                .find(|(other, _)| other == name)
                .map(|(_, value)| value)
                .ok_or(NoSuchPlace),
            (TreeKind::Array(elements), Step::Index(index)) => elements
                .get_mut(*index)
                .map(|element| &mut element.value)
                .ok_or(NoSuchPlace),
            _ => Err(NoSuchPlace),
        }
    }

    /// The element at this position, to be changed.
    pub fn element_mut(&mut self, index: usize) -> Result<&mut Element, NoSuchPlace> {
        match &mut self.kind {
            TreeKind::Array(elements) => elements.get_mut(index).ok_or(NoSuchPlace),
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

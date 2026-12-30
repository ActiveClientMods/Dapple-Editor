//! The values of a text together with where they stand in it.

use std::ops::Range;

use jsonc_parser::ast;
use serde_json::{Map, Value};

use crate::path::Step;

/// A value and its place in the text.
#[derive(Debug, Clone)]
pub struct Node {
    /// Where the value stands, in bytes.
    pub range: Range<usize>,
    /// What the value is.
    pub kind: NodeKind,
}

/// What a [`Node`] holds.
#[derive(Debug, Clone)]
pub enum NodeKind {
    /// A text, number, yes or no, or `null`.
    Scalar(Value),
    /// A list with its elements.
    Array(Vec<Node>),
    /// An object with its properties in the order of the text. A name can occur twice.
    Object(Vec<Property>),
}

/// A name and its value in an object.
#[derive(Debug, Clone)]
pub struct Property {
    /// The name, without quotes and escapes.
    pub name: String,
    /// Where the name stands, with its quotes.
    pub name_range: Range<usize>,
    /// The value.
    pub value: Node,
}

impl Property {
    /// Where the name and the value stand together.
    pub fn range(&self) -> Range<usize> {
        self.name_range.start..self.value.range.end
    }
}

impl Node {
    /// Reads a parsed value. Fails with the place of a number that is too large to be read.
    pub fn from_ast(value: &ast::Value) -> Result<Self, Range<usize>> {
        let (range, kind) = match value {
            ast::Value::StringLit(text) => (
                text.range,
                NodeKind::Scalar(Value::String(text.value.to_string())),
            ),
            ast::Value::NumberLit(number) => {
                let parsed = serde_json::from_str(number.value)
                    .map_err(|_| number.range.start..number.range.end)?;
                (number.range, NodeKind::Scalar(Value::Number(parsed)))
            }
            ast::Value::BooleanLit(boolean) => {
                (boolean.range, NodeKind::Scalar(Value::Bool(boolean.value)))
            }
            ast::Value::NullKeyword(null) => (null.range, NodeKind::Scalar(Value::Null)),
            ast::Value::Array(array) => {
                let elements: Result<_, _> = array.elements.iter().map(Self::from_ast).collect();
                (array.range, NodeKind::Array(elements?))
            }
            ast::Value::Object(object) => {
                let properties: Result<_, _> =
                    object.properties.iter().map(property_from_ast).collect();
                (object.range, NodeKind::Object(properties?))
            }
        };
        Ok(Self {
            range: range.start..range.end,
            kind,
        })
    }

    /// The value without its place. Of a name that occurs twice, the last one counts.
    pub fn to_value(&self) -> Value {
        match &self.kind {
            NodeKind::Scalar(value) => value.clone(),
            NodeKind::Array(elements) => elements.iter().map(Self::to_value).collect(),
            NodeKind::Object(properties) => Value::Object(
                properties
                    .iter()
                    .map(|property| (property.name.clone(), property.value.to_value()))
                    .collect::<Map<_, _>>(),
            ),
        }
    }

    /// The value with this name. Of a name that occurs twice, the last one counts.
    pub fn property(&self, name: &str) -> Option<&Self> {
        match &self.kind {
            NodeKind::Object(properties) => properties
                .iter()
                .rfind(|property| property.name == name)
                .map(|property| &property.value),
            _ => None,
        }
    }

    /// The value behind a step, and where it starts together with its name. Of a name that occurs twice, the
    /// last one counts.
    pub fn child(&self, step: &Step) -> Option<(usize, &Self)> {
        match (&self.kind, step) {
            (NodeKind::Object(properties), Step::Name(name)) => properties
                .iter()
                .rfind(|property| property.name == *name)
                .map(|property| (property.name_range.start, &property.value)),
            (NodeKind::Array(elements), Step::Index(index)) => {
                elements.get(*index).map(|node| (node.range.start, node))
            }
            _ => None,
        }
    }

    /// The value at the end of a way.
    pub fn find(&self, steps: &[Step]) -> Option<&Self> {
        steps
            .iter()
            .try_fold(self, |node, step| node.child(step).map(|(_, child)| child))
    }

    /// The element at this position of a list.
    pub fn element(&self, index: usize) -> Option<&Self> {
        match &self.kind {
            NodeKind::Array(elements) => elements.get(index),
            _ => None,
        }
    }

    /// The places of the elements or properties, in the order of the text.
    pub fn item_ranges(&self) -> Vec<Range<usize>> {
        match &self.kind {
            NodeKind::Scalar(_) => Vec::new(),
            NodeKind::Array(elements) => elements.iter().map(|node| node.range.clone()).collect(),
            NodeKind::Object(properties) => properties.iter().map(Property::range).collect(),
        }
    }

    /// The values directly inside this one, in the order of the text.
    pub fn children(&self) -> Vec<&Self> {
        match &self.kind {
            NodeKind::Scalar(_) => Vec::new(),
            NodeKind::Array(elements) => elements.iter().collect(),
            NodeKind::Object(properties) => {
                properties.iter().map(|property| &property.value).collect()
            }
        }
    }
}

/// Reads one parsed property. Fails like [`Node::from_ast`].
fn property_from_ast(property: &ast::ObjectProp) -> Result<Property, Range<usize>> {
    let name_range = match &property.name {
        ast::ObjectPropName::String(name) => name.range,
        ast::ObjectPropName::Word(name) => name.range,
    };
    Ok(Property {
        name: property.name.as_str().to_owned(),
        name_range: name_range.start..name_range.end,
        value: Node::from_ast(&property.value)?,
    })
}

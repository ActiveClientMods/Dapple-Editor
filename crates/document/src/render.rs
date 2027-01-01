//! Works out what has to change in the original text.

use std::ops::Range;

use serde_json::{Map, Value};

use crate::container::{Container, NewItem, Slot};
use crate::document::Document;
use crate::layout;
use crate::node::{Node, NodeKind, Property};
use crate::splice::Splice;
use crate::tree::{Element, Tree};
use crate::write::write_value;

/// The difference between the original text and the wanted values.
#[derive(Debug, Default)]
pub struct Rendering {
    /// What changes in the text.
    pub splices: Vec<Splice>,
    /// The original values that are removed or replaced. Comments in them go with them.
    pub dropped: Vec<Range<usize>>,
}

/// Compares the original with the wanted values.
pub fn render(original: &Document, wanted: &Tree) -> Rendering {
    let mut renderer = Renderer {
        text: original.text(),
        root: original.root(),
        rendering: Rendering::default(),
    };
    renderer.visit(original.root(), wanted, None);
    renderer.rendering
}

/// Walks through the original and the wanted values at the same time.
struct Renderer<'text> {
    /// The original text.
    text: &'text str,
    /// The outermost original value.
    root: &'text Node,
    /// What was found so far.
    rendering: Rendering,
}

impl<'text> Renderer<'text> {
    /// Compares one value. Equal values keep their text, however they are written.
    fn visit(&mut self, node: &'text Node, wanted: &Tree, parent: Option<&Node>) {
        if node.to_value() == wanted.to_value() {
            return;
        }
        match (&node.kind, wanted) {
            (NodeKind::Array(elements), Tree::Array(wanted)) => {
                self.visit_array(node, elements, wanted);
            }
            (NodeKind::Object(properties), Tree::Object(wanted)) => {
                self.visit_object(node, properties, wanted);
            }
            _ => self.replace(node, wanted, parent),
        }
    }

    /// Compares the elements of a list. Those that are kept are compared further in.
    fn visit_array(&mut self, node: &'text Node, elements: &'text [Node], wanted: &[Element]) {
        let mut slots = Vec::with_capacity(wanted.len());
        let mut next_original = 0;
        for element in wanted {
            match element.origin {
                Some(origin) if origin >= next_original && origin < elements.len() => {
                    next_original = origin + 1;
                    slots.push(Slot::Kept(origin));
                    self.visit(&elements[origin], &element.value, Some(node));
                }
                origin => slots.push(Slot::New(NewItem {
                    name: None,
                    value: in_original_order(
                        origin.and_then(|origin| elements.get(origin)),
                        &element.value,
                    ),
                })),
            }
        }
        self.arrange(node, &slots);
    }

    /// Compares the properties of an object. New names go to the end.
    fn visit_object(
        &mut self,
        node: &'text Node,
        properties: &'text [Property],
        wanted: &[(String, Tree)],
    ) {
        let mut slots = Vec::with_capacity(wanted.len());
        for (index, property) in properties.iter().enumerate() {
            let wanted_value = wanted.iter().find(|(name, _)| *name == property.name);
            let Some((_, wanted_value)) = wanted_value else {
                continue;
            };
            slots.push(Slot::Kept(index));
            // Of a name that occurs twice only the last one counts. The others stay as they are
            let is_last = properties[index + 1..]
                .iter()
                .all(|later| later.name != property.name);
            if is_last {
                self.visit(&property.value, wanted_value, Some(node));
            }
        }
        let is_new = |name: &str| properties.iter().all(|property| property.name != name);
        for (name, value) in wanted.iter().filter(|(name, _)| is_new(name)) {
            slots.push(Slot::New(NewItem {
                name: Some(name.clone()),
                value: value.to_value(),
            }));
        }
        self.arrange(node, &slots);
    }

    /// Removes and adds the items of a list or an object.
    fn arrange(&mut self, node: &'text Node, slots: &[Slot]) {
        let items = node.item_ranges();
        let is_kept = |index| {
            slots
                .iter()
                .any(|slot| matches!(slot, Slot::Kept(kept) if *kept == index))
        };
        let dropped = items
            .iter()
            .enumerate()
            .filter(|(index, _)| !is_kept(*index));
        self.rendering
            .dropped
            .extend(dropped.map(|(_, item)| item.clone()));
        if slots.len() == items.len() && (0..items.len()).all(is_kept) {
            return;
        }
        let container = Container::new(self.text, node, self.root);
        self.rendering.splices.extend(container.splices(slots));
    }

    /// Puts a value in the place of one of another kind, or of another text or number.
    fn replace(&mut self, node: &Node, wanted: &Tree, parent: Option<&Node>) {
        let layout = layout::replacement_layout(self.text, node, parent, self.root);
        let style = layout::style(self.text, parent.unwrap_or(node), self.root);
        self.rendering.dropped.push(node.range.clone());
        self.rendering.splices.push(Splice {
            range: node.range.clone(),
            text: write_value(&wanted.to_value(), &layout, style),
        });
    }
}

/// The wanted value with its names in the order that they have while the original text is kept.
///
/// An element can lose its original text when another one that came from the same place is
/// restored, and get it back later. Without this, its names would change their order each time.
fn in_original_order(node: Option<&Node>, wanted: &Tree) -> Value {
    let Some(node) = node else {
        return wanted.to_value();
    };
    let original = node.to_value();
    if original == wanted.to_value() {
        return original;
    }
    match (&original, wanted) {
        (Value::Array(_), Tree::Array(elements)) => elements
            .iter()
            .map(|element| {
                let origin = element.origin.and_then(|origin| node.element(origin));
                in_original_order(origin, &element.value)
            })
            .collect(),
        (Value::Object(original), Tree::Object(properties)) => {
            let old = original
                .keys()
                .filter_map(|name| Some((name, wanted.property(name)?)));
            let new = properties
                .iter()
                .filter(|(name, _)| !original.contains_key(name))
                .map(|(name, value)| (name, value));
            old.chain(new)
                .map(|(name, value)| (name.clone(), in_original_order(node.property(name), value)))
                .collect::<Map<_, _>>()
                .into()
        }
        _ => wanted.to_value(),
    }
}

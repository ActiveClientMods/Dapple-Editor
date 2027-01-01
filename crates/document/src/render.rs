//! Works out what has to change in the original text.

use std::ops::Range;

use crate::container::{Container, NewItem, Slot};
use crate::document::Document;
use crate::layout;
use crate::new_value::{Copy, NewValue};
use crate::node::{Node, NodeKind, Property};
use crate::splice::{self, Overlap, Splice};
use crate::tree::{Element, Tree, TreeKind};
use crate::write::write_value;

/// The difference between the original text and the wanted values.
#[derive(Debug, Default)]
pub struct Rendering {
    /// What changes in the text.
    pub splices: Vec<Splice>,
    /// The original values that are removed or replaced. Comments in them go with them.
    pub dropped: Vec<Range<usize>>,
}

impl Rendering {
    /// The comments that have to be in a part of the text afterwards, from top to bottom: those
    /// outside of dropped values, and those that were copied.
    pub fn comments(&self, original: &Document, part: &Range<usize>) -> Vec<String> {
        let is_inside = |outer: &Range<usize>, comment: &Range<usize>| {
            outer.start <= comment.start && comment.end <= outer.end
        };
        let kept = original
            .comments()
            .iter()
            .filter(|comment| is_inside(part, comment))
            .filter(|comment| !self.dropped.iter().any(|value| is_inside(value, comment)))
            .map(|comment| (comment.start, original.text()[comment.clone()].to_owned()));
        let copied = self.splices.iter().flat_map(|splice| {
            let comments = splice.comments.iter().cloned();
            comments.map(|comment| (splice.range.start, comment))
        });
        // What is added at the place of a comment stands before it
        let mut comments: Vec<_> = copied.chain(kept).collect();
        comments.sort_by_key(|(place, _)| *place);
        comments.into_iter().map(|(_, comment)| comment).collect()
    }
}

/// Compares the original with the wanted values.
///
/// Fails when two changes inside of a copied value want to change the same piece of text.
pub fn render(original: &Document, wanted: &Tree) -> Result<Rendering, Overlap> {
    let mut renderer = Renderer::new(original);
    renderer.visit(original.root(), wanted, None)?;
    Ok(renderer.rendering)
}

/// Walks through the original and the wanted values at the same time.
struct Renderer<'text> {
    /// The original.
    original: &'text Document,
    /// The original text.
    text: &'text str,
    /// The outermost original value.
    root: &'text Node,
    /// What was found so far.
    rendering: Rendering,
}

impl<'text> Renderer<'text> {
    /// Starts without having found anything.
    fn new(original: &'text Document) -> Self {
        Self {
            original,
            text: original.text(),
            root: original.root(),
            rendering: Rendering::default(),
        }
    }

    /// Compares one value with the one at its place, or takes the text of the place where it was
    /// restored from.
    fn visit(
        &mut self,
        node: &'text Node,
        wanted: &Tree,
        parent: Option<&Node>,
    ) -> Result<(), Overlap> {
        match wanted.source(self.root) {
            Some(source) if !std::ptr::eq(source, node) => {
                let value = self.new_value(wanted, None, None)?;
                self.replace(node, &value, parent);
                Ok(())
            }
            _ => self.compare(node, wanted, parent),
        }
    }

    /// Compares one value. Equal values keep their text, however they are written.
    fn compare(
        &mut self,
        node: &'text Node,
        wanted: &Tree,
        parent: Option<&Node>,
    ) -> Result<(), Overlap> {
        if node.to_value() == wanted.to_value() {
            return Ok(());
        }
        match (&node.kind, &wanted.kind) {
            (NodeKind::Array(elements), TreeKind::Array(wanted)) => {
                self.visit_array(node, elements, wanted)
            }
            (NodeKind::Object(properties), TreeKind::Object(wanted)) => {
                self.visit_object(node, properties, wanted)
            }
            _ => {
                let value = self.fresh_value(wanted)?;
                self.replace(node, &value, parent);
                Ok(())
            }
        }
    }

    /// Compares the elements of a list. Those that are kept are compared further in.
    ///
    /// Only elements in the order of the original can be kept. The others are copied.
    fn visit_array(
        &mut self,
        node: &'text Node,
        elements: &'text [Node],
        wanted: &[Element],
    ) -> Result<(), Overlap> {
        let mut slots = Vec::with_capacity(wanted.len());
        let mut next_original = 0;
        for element in wanted {
            match element.origin {
                Some(origin) if origin >= next_original && origin < elements.len() => {
                    next_original = origin + 1;
                    slots.push(Slot::Kept(origin));
                    self.visit(&elements[origin], &element.value, Some(node))?;
                }
                origin => slots.push(Slot::New(NewItem {
                    name: None,
                    value: self.new_value(
                        &element.value,
                        origin.and_then(|origin| elements.get(origin)),
                        Some(node),
                    )?,
                })),
            }
        }
        self.arrange(node, &slots);
        Ok(())
    }

    /// Writes down what stands at a new place. What comes from the original is copied.
    ///
    /// `origin` is the original value of an element that can't keep its place, and `parent` the
    /// list around it.
    fn new_value(
        &self,
        wanted: &Tree,
        origin: Option<&'text Node>,
        parent: Option<&Node>,
    ) -> Result<NewValue, Overlap> {
        if let Some(source) = wanted.source(self.root) {
            let around = wanted.source_parent(self.root);
            return Ok(NewValue::Copy(self.copy(source, wanted, around)?));
        }
        if let Some(origin) = origin {
            return Ok(NewValue::Copy(self.copy(origin, wanted, parent)?));
        }
        self.fresh_value(wanted)
    }

    /// Writes down a value that the original doesn't have. Values inside of it can still be copies.
    fn fresh_value(&self, wanted: &Tree) -> Result<NewValue, Overlap> {
        Ok(match &wanted.kind {
            TreeKind::Scalar(value) => NewValue::Scalar(value.clone()),
            TreeKind::Array(elements) => NewValue::Array(
                elements
                    .iter()
                    .map(|element| self.new_value(&element.value, None, None))
                    .collect::<Result<_, _>>()?,
            ),
            TreeKind::Object(properties) => NewValue::Object(
                properties
                    .iter()
                    .map(|(name, value)| Ok((name.clone(), self.new_value(value, None, None)?)))
                    .collect::<Result<_, _>>()?,
            ),
        })
    }

    /// Copies an original value with the changes inside of it.
    fn copy(
        &self,
        node: &'text Node,
        wanted: &Tree,
        parent: Option<&Node>,
    ) -> Result<Copy, Overlap> {
        let mut inside = Self::new(self.original);
        inside.compare(node, wanted, parent)?;
        let comments = inside.rendering.comments(self.original, &node.range);
        let start = node.range.start;
        let splices = inside.rendering.splices.into_iter().map(|splice| Splice {
            range: splice.range.start - start..splice.range.end - start,
            ..splice
        });
        let text = splice::apply(&self.text[node.range.clone()], splices.collect())?;
        Ok(Copy {
            text,
            comments,
            holds_values: wanted.holds_values(),
        })
    }

    /// Compares the properties of an object. New names go to the end.
    fn visit_object(
        &mut self,
        node: &'text Node,
        properties: &'text [Property],
        wanted: &[(String, Tree)],
    ) -> Result<(), Overlap> {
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
                self.visit(&property.value, wanted_value, Some(node))?;
            }
        }
        let is_new = |name: &str| properties.iter().all(|property| property.name != name);
        for (name, value) in wanted.iter().filter(|(name, _)| is_new(name)) {
            slots.push(Slot::New(NewItem {
                name: Some(name.clone()),
                value: self.new_value(value, None, None)?,
            }));
        }
        self.arrange(node, &slots);
        Ok(())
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

    /// Puts a value in the place of one of another kind, of another text or number, or from
    /// another place.
    fn replace(&mut self, node: &Node, value: &NewValue, parent: Option<&Node>) {
        let layout = layout::replacement_layout(self.text, node, parent, self.root);
        let style = layout::style(self.text, parent.unwrap_or(node), self.root);
        self.rendering.dropped.push(node.range.clone());
        self.rendering.splices.push(Splice {
            range: node.range.clone(),
            text: write_value(value, &layout, style),
            comments: value.comments(),
        });
    }
}

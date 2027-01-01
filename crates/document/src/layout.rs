//! Finds out how a text is written, so that new values look like their neighbours.

use crate::new_value::NewValue;
use crate::node::{Node, NodeKind};
use crate::trivia::{indentation, is_line_end, line_start};
use crate::write::{Layout, Style};

/// The indentation of a level in a file that doesn't show one.
const DEFAULT_STEP: &str = "  ";

/// Whether a value starts and ends on the same line.
pub fn is_on_one_line(text: &str, node: &Node) -> bool {
    !text[node.range.clone()].contains(is_line_end)
}

/// The first line end of a text, or `\n` if there is none.
pub fn line_end(text: &str) -> &str {
    let Some(start) = text.find(is_line_end) else {
        return "\n";
    };
    if text[start..].starts_with("\r\n") {
        "\r\n"
    } else {
        &text[start..=start]
    }
}

/// What one more level adds to the indentation, judged by the first place that shows it.
///
/// `near` is looked at before the whole document, as some files mix tabs and spaces.
pub fn step<'text>(text: &'text str, near: &Node, root: &Node) -> &'text str {
    find_step(text, near)
        .or_else(|| find_step(text, root))
        .unwrap_or(DEFAULT_STEP)
}

/// Looks for a value that has a line of its own, further in than the value around it.
fn find_step<'text>(text: &'text str, node: &Node) -> Option<&'text str> {
    let outer = indentation(text, node.range.start);
    let own_line = node
        .item_ranges()
        .into_iter()
        .find(|item| line_start(text, item.start) > node.range.start);
    own_line
        .and_then(|item| indentation(text, item.start).strip_prefix(outer))
        .filter(|step| !step.is_empty())
        .or_else(|| {
            node.children()
                .into_iter()
                .find_map(|child| find_step(text, child))
        })
}

/// How the spaces are set, judged by the first places that show it.
pub fn style(text: &str, near: &Node, root: &Node) -> Style {
    let compact = find_compact(text, near)
        .or_else(|| find_compact(text, root))
        .unwrap_or(false);
    let padded = find_padded(text, near)
        .or_else(|| find_padded(text, root))
        .unwrap_or(!compact);
    Style { compact, padded }
}

/// Whether the first name in a value is followed by a colon without a space.
fn find_compact(text: &str, node: &Node) -> Option<bool> {
    if let NodeKind::Object(properties) = &node.kind
        && let Some(property) = properties.first()
    {
        return Some(&text[property.name_range.end..property.value.range.start] == ":");
    }
    node.children()
        .into_iter()
        .find_map(|child| find_compact(text, child))
}

/// Whether the first object on one line has a space after its opening brace.
fn find_padded(text: &str, node: &Node) -> Option<bool> {
    if let NodeKind::Object(properties) = &node.kind
        && !properties.is_empty()
        && is_on_one_line(text, node)
    {
        return Some(!text[node.range.start + 1..].starts_with('"'));
    }
    node.children()
        .into_iter()
        .find_map(|child| find_padded(text, child))
}

/// Whether all objects, or all lists of objects, in a value are written on one line each.
///
/// `like` is the kind of the new value. Without a neighbour of the same kind the answer is no.
pub fn neighbours_use_one_line(text: &str, parent: &Node, like: &NewValue) -> bool {
    let children = parent.children();
    let mut neighbours = children
        .into_iter()
        .filter(|child| match (&child.kind, like) {
            (NodeKind::Object(properties), NewValue::Object(_)) => !properties.is_empty(),
            (NodeKind::Array(elements), NewValue::Array(_)) => elements
                .iter()
                .any(|element| !matches!(element.kind, NodeKind::Scalar(_))),
            _ => false,
        })
        .peekable();
    neighbours.peek().is_some() && neighbours.all(|child| is_on_one_line(text, child))
}

/// The layout for a value that takes the place of another one.
pub fn replacement_layout(text: &str, old: &Node, parent: Option<&Node>, root: &Node) -> Layout {
    let on_shared_line = parent.is_some_and(|parent| is_on_one_line(text, parent));
    if on_shared_line {
        return Layout::OneLine;
    }
    Layout::Lines {
        line_end: line_end(text).to_owned(),
        indentation: indentation(text, old.range.start).to_owned(),
        step: step(text, parent.unwrap_or(old), root).to_owned(),
    }
}

//! Removes items from a list or an object and adds new ones, without touching the others.

use std::ops::Range;

use serde_json::Value;

use crate::layout;
use crate::node::Node;
use crate::splice::Splice;
use crate::trivia::{PieceKind, indentation, is_line_end, is_space, line_start, pieces};
use crate::write::{Layout, Style, write_item};

/// An item that the original doesn't have.
#[derive(Debug, Clone)]
pub struct NewItem {
    /// The name in an object. `None` in a list.
    pub name: Option<String>,
    /// The value.
    pub value: Value,
    /// Its text, if it is copied from the original. Otherwise it is written like its neighbours.
    pub copy: Option<Copy>,
}

/// The text of an original value that stands somewhere else now, with the changes inside of it.
#[derive(Debug, Clone)]
pub struct Copy {
    /// The text.
    pub text: String,
    /// The comments in the text, from top to bottom.
    pub comments: Vec<String>,
}

/// An item of the wanted list or object.
#[derive(Debug, Clone)]
pub enum Slot {
    /// The item at this position in the original.
    Kept(usize),
    /// An item to be added.
    New(NewItem),
}

/// A list or an object in the original text, split into items and commas.
pub struct Container<'text> {
    /// The whole original text.
    text: &'text str,
    /// The list or object.
    node: &'text Node,
    /// The outermost value, for the way the file is written.
    root: &'text Node,
    /// Where the items stand.
    items: Vec<Range<usize>>,
    /// Where the comma after each item stands. The last item often has none.
    commas: Vec<Option<usize>>,
}

/// A place where new items go.
struct InsertionPoint {
    /// The place in the text.
    place: usize,
    /// The line end at this place, if the new items get lines of their own.
    line_end: Option<Range<usize>>,
}

impl<'text> Container<'text> {
    /// Looks at a list or an object.
    pub fn new(text: &'text str, node: &'text Node, root: &'text Node) -> Self {
        let items = node.item_ranges();
        let mut container = Self {
            text,
            node,
            root,
            items,
            commas: Vec::new(),
        };
        container.commas = (0..container.items.len())
            .map(|index| container.find_comma(index))
            .collect();
        container
    }

    /// The splices that turn the original items into the wanted ones.
    ///
    /// Kept items must be in the order of the original.
    pub fn splices(&self, wanted: &[Slot]) -> Vec<Splice> {
        if self.is_free_of_comments() && !wanted.iter().any(|slot| matches!(slot, Slot::Kept(_))) {
            return self.rewrite(wanted);
        }
        let ends_with_comma = self.commas.last().is_some_and(Option::is_some);
        let mut splices = Vec::new();
        let mut removed_commas = Vec::new();
        for (position, slot) in wanted.iter().enumerate() {
            let Slot::Kept(index) = slot else { continue };
            let needs_comma = position + 1 < wanted.len() || ends_with_comma;
            match self.commas[*index] {
                None if needs_comma => {
                    splices.push(insertion(self.items[*index].end, ",".to_owned()))
                }
                Some(comma) if !needs_comma => removed_commas.push(comma),
                _ => {}
            }
        }
        splices.extend(self.removals(wanted, &removed_commas));
        splices.extend(self.insertions(wanted, ends_with_comma));
        splices
    }

    /// Where the space after the opening bracket starts and the closing bracket stands.
    fn inside(&self) -> Range<usize> {
        self.node.range.start + 1..self.node.range.end - 1
    }

    /// Where the next item starts, or the closing bracket stands. `None` asks for the first item.
    fn end_of_gap(&self, after: Option<usize>) -> usize {
        let next = after.map_or(0, |index| index + 1);
        self.items
            .get(next)
            .map_or(self.inside().end, |item| item.start)
    }

    /// The comma between an item and the next one.
    fn find_comma(&self, index: usize) -> Option<usize> {
        pieces(
            self.text,
            self.items[index].end..self.end_of_gap(Some(index)),
        )
        .into_iter()
        .find(|piece| piece.kind == PieceKind::Comma)
        .map(|piece| piece.range.start)
    }

    /// Whether no comment stands between the items.
    fn is_free_of_comments(&self) -> bool {
        let first = self.inside().start..self.end_of_gap(None);
        let others =
            (0..self.items.len()).map(|index| self.items[index].end..self.end_of_gap(Some(index)));
        std::iter::once(first)
            .chain(others)
            .flat_map(|gap| pieces(self.text, gap))
            .all(|piece| piece.kind != PieceKind::Comment)
    }

    /// Replaces everything between the brackets, for when nothing in there is kept.
    fn rewrite(&self, wanted: &[Slot]) -> Vec<Splice> {
        let new_items: Vec<_> = wanted
            .iter()
            .filter_map(|slot| match slot {
                Slot::New(item) => Some(item),
                Slot::Kept(_) => None,
            })
            .collect();
        let splice = |text| {
            vec![Splice {
                range: self.inside(),
                text,
                comments: copied_comments(&new_items),
            }]
        };
        if new_items.is_empty() {
            return splice(String::new());
        }
        let style = self.style();
        let has_only_scalars = new_items
            .iter()
            .all(|item| item.name.is_none() && !crate::write::holds_values(&item.value));
        let was_one_line = !self.items.is_empty() && layout::is_on_one_line(self.text, self.node);
        if has_only_scalars || was_one_line {
            let items: Vec<_> = new_items
                .iter()
                .map(|item| self.write(item, &Layout::OneLine))
                .collect();
            let padding = if style.padded && new_items[0].name.is_some() {
                " "
            } else {
                ""
            };
            return splice(format!(
                "{padding}{}{padding}",
                items.join(style.separator())
            ));
        }
        let line_end = layout::line_end(self.text);
        let outer = indentation(self.text, self.node.range.start);
        let inner = self.item_indentation(None);
        let items: Vec<_> = new_items
            .iter()
            .map(|item| self.write(item, &self.lines(line_end, &inner)))
            .collect();
        let items = items.join(&format!(",{line_end}{inner}"));
        splice(format!("{line_end}{inner}{items}{line_end}{outer}"))
    }

    /// Removes the items that nobody wants any more, and commas that would be left over.
    ///
    /// Comments always stay, as nobody can tell whom they belong to.
    fn removals(&self, wanted: &[Slot], removed_commas: &[usize]) -> Vec<Splice> {
        let is_kept = |index: usize| {
            wanted
                .iter()
                .any(|slot| matches!(slot, Slot::Kept(kept) if *kept == index))
        };
        let mut ranges: Vec<_> = removed_commas
            .iter()
            .map(|comma| *comma..comma + 1)
            .collect();
        for index in (0..self.items.len()).filter(|index| !is_kept(*index)) {
            ranges.push(self.items[index].clone());
            ranges.extend(self.commas[index].map(|comma| comma..comma + 1));
        }
        ranges.sort_by_key(|range| range.start);
        self.join_neighbours(ranges)
            .into_iter()
            .map(|range| Splice {
                range: self.widen(range),
                text: String::new(),
                comments: Vec::new(),
            })
            .collect()
    }

    /// Joins ranges that have only spaces between them.
    fn join_neighbours(&self, ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
        let mut joined: Vec<Range<usize>> = Vec::new();
        for range in ranges {
            match joined.last_mut() {
                Some(last) if self.text[last.end..range.start].chars().all(is_space) => {
                    last.end = range.end;
                }
                _ => joined.push(range),
            }
        }
        joined
    }

    /// Widens a removed range by the spaces, or the whole line, that would be left over.
    fn widen(&self, range: Range<usize>) -> Range<usize> {
        let before = &self.text[..range.start];
        let after = &self.text[range.end..];
        let spaces_before = before.len() - before.trim_end_matches(is_space).len();
        let spaces_after = after.len() - after.trim_start_matches(is_space).len();
        let starts_line = range.start - spaces_before == line_start(self.text, range.start);
        let rest = &after[spaces_after..];
        let ends_line = rest.is_empty() || rest.starts_with(is_line_end);
        let follows_bracket = range.start == self.inside().start;

        if starts_line && ends_line {
            let line_end = match rest {
                rest if rest.starts_with("\r\n") => 2,
                "" => 0,
                _ => 1,
            };
            range.start - spaces_before..range.end + spaces_after + line_end
        } else if ends_line {
            range.start - spaces_before..range.end
        } else if starts_line || spaces_before > 0 || follows_bracket {
            range.start..range.end + spaces_after
        } else {
            range
        }
    }

    /// Adds the new items, each after the kept item before it.
    fn insertions(&self, wanted: &[Slot], ends_with_comma: bool) -> Vec<Splice> {
        let mut splices = Vec::new();
        let mut anchor = None;
        let mut group = Vec::new();
        for (position, slot) in wanted.iter().enumerate() {
            match slot {
                Slot::Kept(index) => {
                    anchor = Some(*index);
                }
                Slot::New(item) => {
                    group.push(item);
                    let is_last = position + 1 == wanted.len();
                    if is_last || matches!(wanted[position + 1], Slot::Kept(_)) {
                        let needs_comma = !is_last || ends_with_comma;
                        splices.push(self.insert_group(anchor, &group, needs_comma));
                        group.clear();
                    }
                }
            }
        }
        splices
    }

    /// Adds items after a kept one, or after the opening bracket.
    fn insert_group(&self, anchor: Option<usize>, group: &[&NewItem], needs_comma: bool) -> Splice {
        let point = self.insertion_point(anchor);
        let last_comma = if needs_comma { "," } else { "" };
        let add = |text| Splice {
            comments: copied_comments(group),
            ..insertion(point.place, text)
        };
        if let Some(line_end) = point.line_end {
            let line_end = &self.text[line_end];
            let indentation = self.item_indentation(anchor);
            let layout = self.lines(line_end, &indentation);
            let items: Vec<_> = group
                .iter()
                .map(|item| format!("{line_end}{indentation}{}", self.write(item, &layout)))
                .collect();
            return add(format!("{}{last_comma}", items.join(",")));
        }

        let space = self.style().separator().trim_start_matches(',');
        let items: Vec<_> = group
            .iter()
            .map(|item| self.write(item, &Layout::OneLine))
            .collect();
        let items = items.join(self.style().separator());
        let has_space_after = self.text[point.place..].starts_with(is_space);
        let text = match anchor {
            Some(_) => format!("{space}{items}{last_comma}"),
            None if has_space_after => format!(" {items}{last_comma}"),
            None if needs_comma => format!("{items},{space}"),
            None => items,
        };
        add(text)
    }

    /// Finds the place after an item and its comma. A comment behind them stays with the item.
    fn insertion_point(&self, anchor: Option<usize>) -> InsertionPoint {
        let start = match anchor {
            None => self.inside().start,
            Some(index) => self.commas[index].map_or(self.items[index].end, |comma| comma + 1),
        };
        let line_end = pieces(self.text, start..self.end_of_gap(anchor))
            .into_iter()
            .find(|piece| piece.kind == PieceKind::LineEnd)
            .map(|piece| piece.range);
        InsertionPoint {
            place: line_end.as_ref().map_or(start, |range| range.start),
            line_end,
        }
    }

    /// The indentation for a new item after this one.
    fn item_indentation(&self, anchor: Option<usize>) -> String {
        let has_own_line =
            |item: &&Range<usize>| line_start(self.text, item.start) > self.node.range.start;
        let neighbour = anchor
            .map(|index| &self.items[index])
            .filter(has_own_line)
            .or_else(|| self.items.iter().find(has_own_line));
        neighbour.map_or_else(
            || {
                let outer = indentation(self.text, self.node.range.start);
                format!("{outer}{}", layout::step(self.text, self.node, self.root))
            },
            |item| indentation(self.text, item.start).to_owned(),
        )
    }

    /// The layout for items that get lines of their own.
    fn lines(&self, line_end: &str, indentation: &str) -> Layout {
        Layout::Lines {
            line_end: line_end.to_owned(),
            indentation: indentation.to_owned(),
            step: layout::step(self.text, self.node, self.root).to_owned(),
        }
    }

    /// Writes a new item like the ones around it. A copy is already written.
    fn write(&self, item: &NewItem, layout: &Layout) -> String {
        if let Some(copy) = &item.copy {
            return copy.text.clone();
        }
        let layout = if layout::neighbours_use_one_line(self.text, self.node, &item.value) {
            &Layout::OneLine
        } else {
            layout
        };
        write_item(item.name.as_deref(), &item.value, layout, self.style())
    }

    /// How spaces are set in this list or object.
    fn style(&self) -> Style {
        layout::style(self.text, self.node, self.root)
    }
}

/// Adds a text and removes nothing.
fn insertion(place: usize, text: String) -> Splice {
    Splice {
        range: place..place,
        text,
        comments: Vec::new(),
    }
}

/// The comments that new items bring with them.
fn copied_comments(items: &[&NewItem]) -> Vec<String> {
    items
        .iter()
        .filter_map(|item| item.copy.as_ref())
        .flat_map(|copy| copy.comments.iter().cloned())
        .collect()
}

//! Where hotkeys are in a file for `whkd`, and where new ones can go.
//!
//! `whkd` reads the hotkeys that are different in each program only when they are above all others.

use std::ops::{Range, RangeInclusive};

use super::whkdrc::{Whkdrc, lines};
use crate::edit::line_ending;
use crate::hotkey::{Action, Hotkey};

/// The lines of a hotkey.
pub struct Place<'text> {
    /// Where the first one starts.
    pub start: usize,
    /// Where the line after them starts.
    pub next: usize,
    /// The space in front of the keys.
    pub indent: &'text str,
}

impl Whkdrc {
    /// The place of a hotkey.
    pub(super) fn place_of(&self, hotkey: &Hotkey) -> Place<'_> {
        let Range { start, end } = self.place_of_lines(hotkey.lines.clone());
        Place {
            start,
            next: end,
            indent: &self.text()[start..hotkey.keys_at.start],
        }
    }

    /// Where whole lines are, with their endings.
    pub(super) fn place_of_lines(&self, own: RangeInclusive<usize>) -> Range<usize> {
        let mut own = lines(self.text())
            .skip(*own.start())
            .take(own.clone().count());
        let (start, end) = own.next().map_or((0, 0), |line| (line.start, line.next));
        start..own.last().map_or(end, |line| line.next)
    }

    /// How many hotkeys are different in each program. They are the first ones.
    pub(super) fn count_blocks(&self) -> usize {
        let is_block = |hotkey: &&Hotkey| matches!(hotkey.action, Action::PerProgram(_));
        self.hotkeys().iter().take_while(is_block).count()
    }

    /// Where the line after the last hotkey starts that is different in each program. Without one, that is the
    /// line after the settings.
    pub(super) fn end_of_blocks(&self) -> usize {
        let last = self.hotkeys()[..self.count_blocks()].last();
        last.map_or(self.settings_end(), |hotkey| self.place_of(hotkey).next)
    }
}

/// Puts lines into a text at `at`, where a line starts or the text ends. The end of the text stays as it is.
fn insert_lines(text: &str, at: usize, new: &str) -> String {
    let ending = line_ending(text);
    let is_start = at == 0 || text[..at].ends_with('\n');
    let (before, after) = text.split_at(at);
    if is_start {
        format!("{before}{new}{ending}{after}")
    } else {
        format!("{before}{ending}{new}{after}")
    }
}

/// Moves whole lines to `to`, where another line starts or the text ends. The end of the text stays as it is.
pub fn move_lines(text: &str, from: Range<usize>, to: usize) -> String {
    let moved = &text[from.clone()];
    let mut rest = format!("{}{}", &text[..from.start], &text[from.end..]);
    let to = if to >= from.end { to - from.len() } else { to };
    let without_ending = moved.trim_end_matches(['\r', '\n']);
    if without_ending.len() == moved.len() {
        // They were the last ones, without a line ending. The new last line has none either
        rest.truncate(rest.trim_end_matches(['\r', '\n']).len());
    }
    let to = to.min(rest.len());
    insert_lines(&rest, to, without_ending)
}

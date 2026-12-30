//! Corrects lines that `whkd` can't read.

use super::broken_part::BrokenPart;
use super::open_ends::is_open;
use super::per_program;
use super::places::move_lines;
use super::whkdrc::Whkdrc;
use crate::edit::{BrokenId, EditError, Meaning, line_ending, meanings};
use crate::hotkey::{Action, Hotkey};

impl Whkdrc {
    /// Replaces lines that `whkd` can't read, or removes them if there is no new text. New hotkeys move when `whkd`
    /// wouldn't read them in that place.
    pub(super) fn correct(&self, id: &BrokenId, text: &str) -> Result<Self, EditError> {
        let index = self.find_broken(id)?;
        let broken = &self.broken()[index];
        let new = text.trim();
        let hotkeys = self.read_new(new)?;

        let new = new.replace("\r\n", "\n");
        let new = new.replace('\n', line_ending(self.text()));
        let place = self.place_of_lines(broken.lines.clone());
        let above = self.hotkeys().iter();
        let above = above
            .take_while(|hotkey| hotkey.lines.end() < broken.lines.start())
            .count();

        let mut text = self.text().to_owned();
        let mut position = above;
        if new.is_empty() {
            text.replace_range(place, "");
        } else {
            text.replace_range(broken.at.clone(), &new);
            let grown = |at: usize| at + new.len() - broken.at.len();
            let (blocks, end) = (self.count_blocks(), self.end_of_blocks());
            let target = match kind_of(&hotkeys) {
                Some(Kind::Block) if above > blocks => Some(end),
                Some(Kind::Line) if above < blocks => Some(grown(end)),
                _ => None,
            };
            if let Some(target) = target {
                text = move_lines(&text, place.start..grown(place.end), target);
                position = blocks;
            }
        }
        let mut expected = meanings(self.hotkeys());
        expected.splice(position..position, hotkeys.iter().map(Meaning::from));
        self.accept(text, &expected, Some(index))
    }

    /// Reads a new file and makes sure that it has exactly these hotkeys, and the same broken lines as before
    /// without the one at `corrected`.
    pub(super) fn accept(
        &self,
        text: String,
        expected: &[Meaning],
        corrected: Option<usize>,
    ) -> Result<Self, EditError> {
        let changed =
            Self::from_text(text, self.layout().clone()).map_err(|_| EditError::ChangesMore)?;
        let before = self.broken().iter().enumerate();
        let mut before = before.filter(|(index, _)| Some(*index) != corrected);
        let count = before.clone().count();
        for part in changed.broken() {
            let is_same =
                |old: &BrokenPart| (&old.text, &old.mistake) == (&part.text, &part.mistake);
            if !before.any(|(_, old)| is_same(old)) {
                return Err(match corrected {
                    Some(_) => EditError::Whkd(part.mistake.clone()),
                    None => EditError::ChangesMore,
                });
            }
        }
        // A correction can also make the settings below it possible
        if changed.broken().len() < count && corrected.is_none() {
            Err(EditError::BrokenFirst)
        } else if meanings(changed.hotkeys()) == expected {
            Ok(changed)
        } else {
            Err(EditError::ChangesMore)
        }
    }

    /// Finds broken lines. If the file changed since, the only ones with the same text are meant.
    fn find_broken(&self, id: &BrokenId) -> Result<usize, EditError> {
        let parts = self.broken().iter().enumerate();
        let mut same = parts.filter(|(_, part)| part.text == id.text);
        let is_in_place = |(_, part): &(usize, &BrokenPart)| *part.lines.start() == id.first;
        if let Some((index, _)) = same.clone().find(is_in_place) {
            return Ok(index);
        }
        match (same.next(), same.next()) {
            (Some((index, _)), None) => Ok(index),
            _ => Err(EditError::Gone),
        }
    }

    /// Reads new lines without the rest of the file, and makes sure that their hotkeys are possible.
    fn read_new(&self, new: &str) -> Result<Vec<Hotkey>, EditError> {
        let shell = if self.is_powershell() {
            "powershell"
        } else {
            "cmd"
        };
        let alone = Self::from_text(format!(".shell {shell}\n{new}"), self.layout().clone())
            .map_err(|_| EditError::ChangesMore)?;
        if let Some(broken) = alone.broken().first() {
            return Err(EditError::Whkd(broken.mistake.clone()));
        }
        for hotkey in alone.hotkeys() {
            self.expect_free(&hotkey.keys, None)?;
            self.expect_closed(&hotkey.action)?;
        }
        Ok(alone.hotkeys().to_vec())
    }

    /// Makes sure that the shell doesn't wait for the end of a text or a bracket.
    pub(super) fn expect_closed(&self, action: &Action) -> Result<(), EditError> {
        let is_waiting = match action {
            Action::PerProgram(text) => {
                let lines: Vec<&str> = text.lines().collect();
                let commands = per_program::commands(&lines).map_err(EditError::Whkd)?;
                commands.into_iter().any(is_open)
            }
            Action::Command(text) | Action::Code(text) => is_open(text),
            Action::LikeNext | Action::Function => false,
        };
        if self.is_powershell() && is_waiting {
            Err(EditError::Open)
        } else {
            Ok(())
        }
    }
}

/// The two kinds of hotkeys that `whkd` only reads in this order.
enum Kind {
    /// It is different in each program.
    Block,
    /// It is the same in all of them.
    Line,
}

/// The kind of hotkeys that are all alike.
fn kind_of(hotkeys: &[Hotkey]) -> Option<Kind> {
    let is_block = |hotkey: &Hotkey| matches!(hotkey.action, Action::PerProgram(_));
    let blocks = hotkeys.iter().filter(|hotkey| is_block(hotkey)).count();
    match blocks {
        _ if hotkeys.is_empty() => None,
        0 => Some(Kind::Line),
        _ if blocks == hotkeys.len() => Some(Kind::Block),
        _ => None,
    }
}

//! Changes of single hotkeys in a file for `whkd`.

use super::places::move_lines;
use super::whkdrc::{Whkdrc, read_action, without_comment};
use super::{keys, per_program};
use crate::edit::{
    Edit, EditError, HotkeyId, Meaning, NewAction, Plan, find_hotkey, line_ending, meanings,
    read_command,
};
use crate::hotkey::{Action, Hotkey};
use crate::keys::Keys;

impl Whkdrc {
    /// Makes a change and returns the new file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the change isn't possible, or when it would change more than
    /// the one hotkey.
    pub fn apply(&self, edit: &Edit) -> Result<Self, EditError> {
        let plan = match edit {
            Edit::SetKeys { hotkey, keys } => self.plan_keys(self.find(hotkey)?, keys)?,
            Edit::SetAction { hotkey, action } => {
                return self.set_action(self.find(hotkey)?, action);
            }
            Edit::Remove { hotkey } => self.plan_removal(self.find(hotkey)?)?,
            Edit::Add {
                after,
                keys,
                action,
            } => {
                let after = after.as_ref().map(|hotkey| self.find(hotkey)).transpose()?;
                self.plan_addition(after, keys, action)?
            }
            Edit::Correct { broken, text } => return self.correct(broken, text),
        };
        self.accept(plan.write(self.text()), &plan.expected, None)
    }

    /// Finds a hotkey.
    fn find(&self, id: &HotkeyId) -> Result<usize, EditError> {
        find_hotkey(self.text(), self.hotkeys(), id)
    }

    /// Makes sure that these keys do nothing else yet.
    pub(super) fn expect_free(&self, keys: &Keys, own: Option<usize>) -> Result<(), EditError> {
        let mut others = self
            .hotkeys()
            .iter()
            .enumerate()
            .filter(|(index, _)| Some(*index) != own)
            .map(|(_, other)| &other.keys)
            .chain(self.pause());
        if others.any(|other| other.is_same_as(keys)) {
            Err(EditError::Taken(keys.text()))
        } else {
            Ok(())
        }
    }

    /// Plans other keys for a hotkey. The signs behind the keys of several lines stay below each other.
    fn plan_keys(&self, index: usize, typed: &str) -> Result<Plan, EditError> {
        let hotkey = &self.hotkeys()[index];
        let keys = Keys::from_typed(typed)?;
        self.expect_free(&keys, Some(index))?;
        let mut expected = meanings(self.hotkeys());
        if keys.says_the_same(&hotkey.keys) {
            // The same keys can be written in several ways. The one of the file stays
            return Ok(Plan {
                at: 0..0,
                text: String::new(),
                expected,
            });
        }
        let written = keys::write(&keys, self.layout())?;
        expected[index].keys = keys.to_script();
        let gap = self.gap_after(hotkey);
        let width = width(&self.text()[hotkey.keys_at.clone()]) + gap;
        let padding = if gap > 1 {
            width.saturating_sub(self::width(&written)).max(1)
        } else {
            gap
        };
        Ok(Plan {
            at: hotkey.keys_at.start..hotkey.keys_at.end + gap,
            text: format!("{written}{}", " ".repeat(padding)),
            expected,
        })
    }

    /// Lets a hotkey do something else. It moves when `whkd` wouldn't read it any more in its old place.
    fn set_action(&self, index: usize, action: &NewAction) -> Result<Self, EditError> {
        let mut plan = self.plan_action(index, action)?;
        let place = self.place_of(&self.hotkeys()[index]);
        let blocks = self.count_blocks();
        let grown = |at: usize| at + plan.text.len() - plan.at.len();
        let mut text = plan.write(self.text());
        let is_block = matches!(action, NewAction::PerProgram(_));
        let target = if is_block && index > blocks {
            Some((blocks, self.end_of_blocks()))
        } else if !is_block && index + 1 < blocks {
            Some((blocks - 1, grown(self.end_of_blocks())))
        } else {
            None
        };
        if let Some((position, to)) = target {
            text = move_lines(&text, place.start..grown(place.next), to);
            let moved = plan.expected.remove(index);
            plan.expected.insert(position, moved);
        }
        self.accept(text, &plan.expected, None)
    }

    /// Plans something else that a hotkey does.
    fn plan_action(&self, index: usize, action: &NewAction) -> Result<Plan, EditError> {
        let hotkey = &self.hotkeys()[index];
        let line = self.place_of(hotkey);
        let code = self.write(action, line.indent)?;
        let mut expected = meanings(self.hotkeys());
        expected[index].action = code.action;
        let was_block = matches!(hotkey.action, Action::PerProgram(_));
        let is_block = matches!(action, NewAction::PerProgram(_));
        let (start, text) = if was_block == is_block {
            (hotkey.code_at.start, code.text)
        } else {
            let sign = if is_block { " " } else { " : " };
            (hotkey.keys_at.end, format!("{sign}{}", code.text))
        };
        Ok(Plan {
            at: start..hotkey.code_at.end,
            text,
            expected,
        })
    }

    /// Plans to remove a hotkey with its lines.
    fn plan_removal(&self, index: usize) -> Result<Plan, EditError> {
        if self.hotkeys().len() == 1 {
            return Err(EditError::LastOne);
        }
        let line = self.place_of(&self.hotkeys()[index]);
        let mut expected = meanings(self.hotkeys());
        expected.remove(index);
        Ok(Plan {
            at: line.start..line.next,
            text: String::new(),
            expected,
        })
    }

    /// Plans a new hotkey. Without another one before it, it comes last. One that is different in each program
    /// goes to the others of its kind.
    fn plan_addition(
        &self,
        after: Option<usize>,
        typed: &str,
        action: &NewAction,
    ) -> Result<Plan, EditError> {
        let keys = Keys::from_typed(typed)?;
        self.expect_free(&keys, None)?;
        let written = keys::write(&keys, self.layout())?;
        let ending = line_ending(self.text());

        let is_block = matches!(action, NewAction::PerProgram(_));
        let last_block = self.count_blocks().checked_sub(1);
        let before = if is_block {
            after
                .filter(|index| Some(*index) < last_block)
                .or(last_block)
        } else {
            after.map(|index| last_block.map_or(index, |last| index.max(last)))
        };
        let neighbour = before.map(|index| &self.hotkeys()[index]);
        let (place, indent) = match neighbour.map(|hotkey| self.place_of(hotkey)) {
            Some(place) => (place.next, place.indent),
            None if is_block => (self.end_of_blocks(), ""),
            None => (self.text().len(), ""),
        };
        let code = self.write(action, indent)?;
        let sign = if is_block {
            " ".to_owned()
        } else {
            // The sign goes below the one of the hotkey before it
            let column = neighbour.map_or(0, |hotkey| {
                width(&self.text()[hotkey.keys_at.clone()]) + self.gap_after(hotkey)
            });
            let padding = column.saturating_sub(width(&written)).max(1);
            format!("{}: ", " ".repeat(padding))
        };
        let line = format!("{indent}{written}{sign}{}", code.text);
        let mut expected = meanings(self.hotkeys());
        let position = match before {
            Some(index) => index + 1,
            None if is_block => 0,
            None => expected.len(),
        };
        expected.insert(
            position,
            Meaning {
                keys: keys.to_script(),
                action: code.action,
                condition: None,
            },
        );
        let is_at_start = place == 0 || self.text()[..place].ends_with('\n');
        Ok(Plan {
            at: place..place,
            text: if is_at_start {
                format!("{line}{ending}")
            } else {
                format!("{ending}{line}")
            },
            expected,
        })
    }

    /// Writes what a hotkey does. `indent` stands before its keys.
    fn write(&self, action: &NewAction, indent: &str) -> Result<Written, EditError> {
        let written = match action {
            NewAction::PerProgram(text) => {
                let lines = per_program::read(text).map_err(EditError::Whkd)?;
                Written {
                    text: per_program::write(&lines, indent, line_ending(self.text())),
                    action: Action::PerProgram(lines),
                }
            }
            NewAction::Command(command) => {
                write_line(&format!("komorebic {}", read_command(command)?))?
            }
            NewAction::Code(code) => write_line(code)?,
        };
        self.expect_closed(&written.action)?;
        Ok(written)
    }

    /// How many spaces are between the keys of a hotkey and the sign after them. There are none if it is in
    /// another line, or if there is a tab.
    fn gap_after(&self, hotkey: &Hotkey) -> usize {
        let after = &self.text()[hotkey.keys_at.end..];
        let gap = after.len() - after.trim_start_matches(' ').len();
        if after[gap..].starts_with([':', '[']) {
            gap
        } else {
            0
        }
    }
}

/// Something that a hotkey does, for a file.
struct Written {
    /// Its text.
    text: String,
    /// How that is read again.
    action: Action,
}

/// Writes a command for the shell.
fn write_line(code: &str) -> Result<Written, EditError> {
    let line = code.trim();
    if line.is_empty() {
        return Err(EditError::NoAction);
    }
    if line.contains(['\n', '\r']) {
        return Err(EditError::OneLine);
    }
    if without_comment(line).0 != line {
        return Err(EditError::CommentSign);
    }
    Ok(Written {
        action: read_action(line),
        text: line.to_owned(),
    })
}

/// How many characters a text has.
fn width(text: &str) -> usize {
    text.chars().count()
}

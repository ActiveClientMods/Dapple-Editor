//! Changes of single hotkeys in a script.

use super::call;
use super::script::{Script, read_condition};
use crate::edit::{
    Edit, EditError, HotkeyId, Meaning, NewAction, Plan, find_hotkey, line_ending, meanings,
    read_command,
};
use crate::hotkey::Action;
use crate::keys::Keys;

impl Script {
    /// Makes a change and returns the new script.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the change isn't possible, or when it would change more than
    /// the one hotkey.
    pub fn apply(&self, edit: &Edit) -> Result<Self, EditError> {
        let plan = match edit {
            Edit::SetKeys { hotkey, keys } => self.plan_keys(self.find(hotkey)?, keys)?,
            Edit::SetAction { hotkey, action } => self.plan_action(self.find(hotkey)?, action)?,
            Edit::Remove { hotkey } => self.plan_removal(self.find(hotkey)?)?,
            Edit::Add {
                after,
                keys,
                action,
            } => {
                let after = after.as_ref().map(|hotkey| self.find(hotkey)).transpose()?;
                self.plan_addition(after, keys, action)?
            }
            // Only files for whkd have lines that can't be read
            Edit::Correct { .. } => return Err(EditError::Gone),
        };
        let changed = Self::from_text(plan.write(self.text()));
        if meanings(changed.hotkeys()) == plan.expected {
            Ok(changed)
        } else {
            Err(EditError::ChangesMore)
        }
    }

    /// Finds a hotkey.
    fn find(&self, id: &HotkeyId) -> Result<usize, EditError> {
        find_hotkey(self.text(), self.hotkeys(), id)
    }

    /// Makes sure that no other hotkey has the same keys under the same condition.
    fn expect_free(
        &self,
        keys: &Keys,
        condition: Option<&String>,
        own: Option<usize>,
    ) -> Result<(), EditError> {
        let is_taken = self.hotkeys().iter().enumerate().any(|(index, other)| {
            Some(index) != own
                && other.condition.as_ref() == condition
                && other.keys.is_same_as(keys)
        });
        if is_taken {
            Err(EditError::Taken(keys.text()))
        } else {
            Ok(())
        }
    }

    /// Plans other keys for a hotkey.
    fn plan_keys(&self, index: usize, typed: &str) -> Result<Plan, EditError> {
        let hotkey = &self.hotkeys()[index];
        let keys = Keys::from_typed(typed)?.listening_like(&hotkey.keys);
        self.expect_free(&keys, hotkey.condition.as_ref(), Some(index))?;
        // The same keys can be written in several ways. The one of the script stays
        let keys = if keys.says_the_same(&hotkey.keys) {
            hotkey.keys.clone()
        } else {
            keys
        };
        let mut expected = meanings(self.hotkeys());
        expected[index].keys = keys.to_script();
        Ok(Plan {
            at: hotkey.keys_at.clone(),
            text: keys.to_script(),
            expected,
        })
    }

    /// Plans something else that a hotkey does.
    fn plan_action(&self, index: usize, action: &NewAction) -> Result<Plan, EditError> {
        let hotkey = &self.hotkeys()[index];
        let old = &self.text()[hotkey.code_at.clone()];
        if hotkey.action == Action::Function {
            return Err(EditError::Function);
        }

        let mut expected = meanings(self.hotkeys());
        if let (NewAction::Command(command), Some(call)) = (action, call::read(old, self.helpers()))
        {
            let command = read_command(command)?;
            let start = hotkey.code_at.start;
            expected[index].action = Action::Command(command.to_owned());
            return Ok(Plan {
                at: start + call.at.start..start + call.at.end,
                text: call::escape(command, call.quote),
                expected,
            });
        }

        let code = self.write(action)?;
        expected[index].action = self.read_action(&code);
        let gap = &self.text()[hotkey.sign_end()..hotkey.code_at.start];
        let (start, text) = if hotkey.action == Action::LikeNext {
            (hotkey.sign_end(), format!(" {code}"))
        } else if gap.contains('\n') {
            // Only a block can start in another line
            if !gap.trim().is_empty() {
                return Err(EditError::CommentBetween);
            }
            (hotkey.sign_end(), format!(" {code}"))
        } else {
            (hotkey.code_at.start, code)
        };
        Ok(Plan {
            at: start..hotkey.code_at.end,
            text,
            expected,
        })
    }

    /// Plans to remove a hotkey with its lines.
    fn plan_removal(&self, index: usize) -> Result<Plan, EditError> {
        let hotkey = &self.hotkeys()[index];
        let mut expected = meanings(self.hotkeys());
        let removed = expected.remove(index);
        let before = index
            .checked_sub(1)
            .map(|before| (before, &self.hotkeys()[before]));
        if let Some((before, sharing)) = before
            && sharing.action == Action::LikeNext
            && hotkey.action != Action::LikeNext
        {
            // The one above did the same, and gets the code now
            expected[before].action = removed.action;
            if !self.text()[sharing.sign_end()..hotkey.keys_at.start]
                .trim()
                .is_empty()
            {
                return Err(EditError::CommentBetween);
            }
            return Ok(Plan {
                at: sharing.sign_end()..hotkey.sign_end(),
                text: String::new(),
                expected,
            });
        }
        let lines = self.lines();
        // An invisible mark at the start of the file is no part of the first line
        let start = lines[*hotkey.lines.start()].start;
        let start = if self.text()[start..].starts_with('\u{feff}') {
            start + '\u{feff}'.len_utf8()
        } else {
            start
        };
        Ok(Plan {
            at: start..lines[*hotkey.lines.end()].next,
            text: String::new(),
            expected,
        })
    }

    /// Plans a new hotkey.
    fn plan_addition(
        &self,
        after: Option<usize>,
        typed: &str,
        action: &NewAction,
    ) -> Result<Plan, EditError> {
        let keys = Keys::from_typed(typed)?;
        let code = self.write(action)?;
        let condition = after.and_then(|index| self.hotkeys()[index].condition.clone());
        self.expect_free(&keys, condition.as_ref(), None)?;

        let place = self.place_after(after);
        let (indent, gap) = after.map_or(("", " "), |index| self.style_of(index));
        let written = keys.to_script();
        let line = format!("{indent}{written}::{gap}{code}");
        let ending = line_ending(self.text());
        let is_at_start = place == 0 || self.text()[..place].ends_with(['\n', '\u{feff}']);
        let mut expected = meanings(self.hotkeys());
        let position = self
            .hotkeys()
            .iter()
            .filter(|one| one.keys_at.start < place)
            .count();
        expected.insert(
            position,
            Meaning {
                keys: written,
                action: self.read_action(&code),
                condition,
            },
        );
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

    /// Where a line after a hotkey starts. Without one, it is the last place where hotkeys always work.
    fn place_after(&self, after: Option<usize>) -> usize {
        let (hotkeys, lines) = (self.hotkeys(), self.lines());
        let Some(mut index) = after else {
            let condition = lines.iter().find(|line| {
                line.depth_before == 0
                    && read_condition(&self.text()[line.text..line.code_end]).is_some()
            });
            return condition.map_or(self.text().len(), |line| line.start);
        };
        // Nothing may come between hotkeys that share their code
        while hotkeys[index].action == Action::LikeNext && index + 1 < hotkeys.len() {
            index += 1;
        }
        if hotkeys[index].action != Action::Function {
            return lines[*hotkeys[index].lines.end()].next;
        }
        while index > 0 && hotkeys[index - 1].action == Action::LikeNext {
            index -= 1;
        }
        lines[*hotkeys[index].lines.start()].start
    }

    /// The space in front of a hotkey, and the one between its sign and its code.
    fn style_of(&self, index: usize) -> (&str, &str) {
        let hotkey = &self.hotkeys()[index];
        let line = &self.lines()[*hotkey.lines.start()];
        let indent = self.text()[line.start..line.text].trim_start_matches('\u{feff}');
        let gap = &self.text()[hotkey.sign_end()..hotkey.code_at.start];
        let has_own = !hotkey.code_at.is_empty() && !gap.contains('\n');
        (indent, if has_own { gap } else { " " })
    }

    /// Writes code for an action.
    fn write(&self, action: &NewAction) -> Result<String, EditError> {
        match action {
            NewAction::Command(command) => {
                Ok(call::write(read_command(command)?, self.helpers().first()))
            }
            NewAction::Code(code) => {
                let code = code.trim().replace("\r\n", "\n");
                if code.is_empty() {
                    return Err(EditError::NoAction);
                }
                let code = if code.contains('\n') && !code.starts_with('{') {
                    let lines: Vec<String> = code.lines().map(indent).collect();
                    format!("{{\n{}\n}}", lines.join("\n"))
                } else {
                    code
                };
                Ok(code.replace('\n', line_ending(self.text())))
            }
            NewAction::PerProgram(_) => Err(EditError::OnlyWhkd),
        }
    }
}

/// Puts a line further to the right, unless nothing is in it.
fn indent(line: &str) -> String {
    if line.trim().is_empty() {
        String::new()
    } else {
        format!("    {line}")
    }
}

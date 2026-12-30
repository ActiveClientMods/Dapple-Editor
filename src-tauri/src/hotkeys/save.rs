//! Reviewing and saving changed hotkeys, and what to do when somebody else changed the script.

use std::cell::Cell;
use std::path::Path;
use std::time::SystemTime;

use autohotkey::{Checked, Started};
use saving::{CheckCandidate, SafeSave, SaveError};
use tracing::{info, warn};

use super::hotkey_file::HotkeyFile;
use super::opened_script::OpenedScript;
use super::{Hotkeys, NOT_EDITABLE, NOTHING_OPEN};
use crate::files::comparison::{ComparedLine, compare};
use crate::files::{FileOnDisk, Reapplied, SaveOutcome};

/// What the user reads when nobody could check the script.
const NOT_CHECKED: &str =
    "Nobody looked for mistakes in the script, as AutoHotkey 2 isn't installed in its usual place.";

impl Hotkeys {
    /// Shows which lines of the script saving would change.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when nothing can be edited.
    pub(super) fn review(&self) -> Result<Vec<Vec<ComparedLine>>, String> {
        let mut opened = self.lock();
        let draft = opened
            .as_mut()
            .ok_or(NOTHING_OPEN)?
            .draft()
            .ok_or(NOT_EDITABLE)?;
        Ok(compare(draft.original().text(), draft.script().text()))
    }

    /// Saves all changes, if `AutoHotkey` finds no mistake in them, and lets a running script use them.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user that says what happened to the script.
    pub(super) fn save(&self) -> Result<SaveOutcome<HotkeyFile>, String> {
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        let content = opened
            .draft()
            .ok_or(NOT_EDITABLE)?
            .script()
            .text()
            .to_owned();
        let path = opened.path().to_owned();
        let is_checked = Cell::new(true);
        let check = |candidate: &Path| {
            self.check(candidate, &path)
                .map(|checked| is_checked.set(checked == Checked::Right))
        };
        let mut outcome = self.replace(opened, content.as_bytes(), &check, "Saved.")?;
        if let SaveOutcome::Saved { messages, .. } = &mut outcome
            && !is_checked.get()
        {
            messages.push(NOT_CHECKED.to_owned());
        }
        Ok(outcome)
    }

    /// Replaces the script by an earlier version. The version from now is kept too, so this can be undone.
    /// Changes that are not saved are gone.
    ///
    /// `AutoHotkey` isn't asked whether it accepts the old version. The user must always get it back.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user that says what happened to the script.
    pub(super) fn restore(&self, id: u64) -> Result<SaveOutcome<HotkeyFile>, String> {
        let content = self.versions()?.read(id)?;
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        info!("Restores an earlier version of the script");
        self.replace(opened, &content, &|_| Ok(()), "Restored.")
    }

    /// Shows which lines of the script on the disk change when an earlier version is restored.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when one of the two can't be read.
    pub(super) fn compare_with_backup(&self, id: u64) -> Result<Vec<Vec<ComparedLine>>, String> {
        let earlier = self.versions()?.read(id)?;
        let opened = self.lock();
        let opened = opened.as_ref().ok_or(NOTHING_OPEN)?;
        Ok(compare(
            &String::from_utf8_lossy(opened.file().content()),
            &String::from_utf8_lossy(&earlier),
        ))
    }

    /// Looks whether somebody else changed the script.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no script is open or it can't be read.
    pub(super) fn compare_with_disk(&self) -> Result<FileOnDisk, String> {
        let opened = self.lock();
        let opened = opened.as_ref().ok_or(NOTHING_OPEN)?;
        let backups = self.backup_store();
        let state = SafeSave::new(&*self.outside.files, &backups).compare(opened.file());
        state
            .map(FileOnDisk::from)
            .map_err(|error| error.to_string())
    }

    /// Reads the script again and makes the changes in it once more, as far as they fit.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the script can't be read or edited now. The changes are then as
    /// before.
    pub(super) fn reapply(&self) -> Result<Reapplied<HotkeyFile, String>, String> {
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        let newer = self.read(opened.path())?;
        let draft = opened.draft().ok_or(NOT_EDITABLE)?;
        let (moved, lost) = OpenedScript::with_changes_of(draft, newer)?;
        info!(lost = lost.len(), "Moved the changes to the newer script");
        *opened = moved;
        Ok(Reapplied {
            file: opened.view(),
            lost,
        })
    }

    /// Replaces the content of the open script and opens the new one. Changes that wait are gone then.
    ///
    /// The first message for the user starts with `done`.
    fn replace(
        &self,
        opened: &mut OpenedScript,
        content: &[u8],
        check: CheckCandidate,
        done: &str,
    ) -> Result<SaveOutcome<HotkeyFile>, String> {
        let backups = self.backup_store();
        let safe = SafeSave::new(&*self.outside.files, &backups);
        let saved = match safe.save(opened.file(), content, check, SystemTime::now()) {
            Ok(saved) => saved,
            Err(SaveError::ChangedOnDisk) => {
                info!("Did not save, as somebody else changed the script");
                return Ok(SaveOutcome::ChangedOnDisk);
            }
            Err(error) => {
                warn!("The script was not saved");
                return Err(error.to_string());
            }
        };
        info!(bytes = content.len(), "Saved the script with hotkeys");
        *opened = OpenedScript::new(saved.file);

        let mut messages = vec![format!("{done} {}", self.start_again(opened.path()))];
        messages.extend(saved.leftovers.iter().map(ToString::to_string));
        Ok(SaveOutcome::Saved {
            file: Box::new(opened.view()),
            messages,
            previous: saved.backup.milliseconds(),
        })
    }

    /// Lets `AutoHotkey` read the new script. If it already refused the old one, the changes aren't to blame,
    /// and saving goes on.
    fn check(&self, candidate: &Path, original: &Path) -> Result<Checked, String> {
        self.outside.program.check_file(candidate).or_else(|error| {
            if self.outside.program.check_file(original).is_err() {
                warn!("AutoHotkey refuses the script, as it did before");
                Ok(Checked::Right)
            } else {
                Err(error.to_string())
            }
        })
    }

    /// Lets the running script use its new file, and says how that ended.
    fn start_again(&self, script: &Path) -> &'static str {
        match self.outside.program.start_again(script) {
            Ok(Started::Again) => "AutoHotkey uses the new hotkeys.",
            Ok(Started::NotRunning) => {
                "AutoHotkey isn't running this script. Start it to use the hotkeys."
            }
            Ok(Started::Failed) => {
                warn!("The script didn't start again");
                "AutoHotkey still uses the old hotkeys. Start the script again yourself."
            }
            Err(error) => {
                warn!(%error, "The script can't be started again");
                "AutoHotkey still uses the old hotkeys. Start the script again yourself."
            }
        }
    }
}

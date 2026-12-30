//! Reviewing and saving changed hotkeys, and what to do when somebody else changed the file.

use std::cell::Cell;
use std::path::Path;
use std::time::SystemTime;

use hotkey_programs::{Checked, Started};
use hotkeys::Program;
use saving::{CheckCandidate, SafeSave, SaveError};
use tracing::{info, warn};

use super::hotkey_file::HotkeyFile;
use super::opened_hotkeys::OpenedHotkeys;
use super::{Hotkeys, NOT_EDITABLE, NOTHING_OPEN, messages};
use crate::files::comparison::{ComparedLine, compare};
use crate::files::{FileOnDisk, Reapplied, SaveOutcome};

impl Hotkeys {
    /// Shows which lines of the file saving would change.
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
        Ok(compare(draft.original().text(), draft.current().text()))
    }

    /// Saves all changes, if nobody finds a mistake in them, and lets the running program use them.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user that says what happened to the file.
    pub(super) fn save(&self) -> Result<SaveOutcome<HotkeyFile>, String> {
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        let content = opened
            .draft()
            .ok_or(NOT_EDITABLE)?
            .current()
            .text()
            .to_owned();
        let (path, program) = (opened.path().to_owned(), opened.program());
        let result = Cell::new(Checked::Right);
        let check = |candidate: &Path| {
            self.check(program, candidate, &path)
                .map(|checked| result.set(checked))
        };
        let mut outcome = self.replace(opened, content.as_bytes(), &check, "Saved.")?;
        if let SaveOutcome::Saved { messages, .. } = &mut outcome {
            messages.extend(messages::about_check(result.get()).map(str::to_owned));
        }
        Ok(outcome)
    }

    /// Replaces the file by an earlier version. The version from now is kept too, so this can be undone.
    /// Changes that are not saved are gone.
    ///
    /// The program isn't asked whether it accepts the old version. The user must always get it back.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user that says what happened to the file.
    pub(super) fn restore(&self, id: u64) -> Result<SaveOutcome<HotkeyFile>, String> {
        let content = self.versions()?.read(id)?;
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        info!("Restores an earlier version of the hotkeys");
        self.replace(opened, &content, &|_| Ok(()), "Restored.")
    }

    /// Shows which lines of the file on the disk change when an earlier version is restored.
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

    /// Looks whether somebody else changed the file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open or it can't be read.
    pub(super) fn compare_with_disk(&self) -> Result<FileOnDisk, String> {
        let opened = self.lock();
        let opened = opened.as_ref().ok_or(NOTHING_OPEN)?;
        let backups = self.backup_store();
        let state = SafeSave::new(&*self.outside.files, &backups).compare(opened.file());
        state
            .map(FileOnDisk::from)
            .map_err(|error| error.to_string())
    }

    /// Reads the file again and makes the changes in it once more, as far as they fit.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be read or edited now. The changes are then as
    /// before.
    pub(super) fn reapply(&self) -> Result<Reapplied<HotkeyFile, String>, String> {
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        let newer = self.read(opened.path())?;
        let draft = opened.draft().ok_or(NOT_EDITABLE)?;
        let (moved, lost) = OpenedHotkeys::with_changes_of(draft, newer, &self.outside.layout())?;
        info!(lost = lost.len(), "Moved the changes to the newer hotkeys");
        *opened = moved;
        Ok(Reapplied {
            file: opened.view(),
            lost,
        })
    }

    /// Replaces the content of the open file and opens the new one. Changes that wait are gone then.
    ///
    /// The first message for the user starts with `done`.
    fn replace(
        &self,
        opened: &mut OpenedHotkeys,
        content: &[u8],
        check: CheckCandidate,
        done: &str,
    ) -> Result<SaveOutcome<HotkeyFile>, String> {
        let backups = self.backup_store();
        let safe = SafeSave::new(&*self.outside.files, &backups);
        let saved = match safe.save(opened.file(), content, check, SystemTime::now()) {
            Ok(saved) => saved,
            Err(SaveError::ChangedOnDisk) => {
                info!("Did not save, as somebody else changed the hotkeys");
                return Ok(SaveOutcome::ChangedOnDisk);
            }
            Err(error) => {
                warn!("The hotkeys were not saved");
                return Err(error.to_string());
            }
        };
        info!(bytes = content.len(), "Saved the file with hotkeys");
        *opened = OpenedHotkeys::new(saved.file, &self.outside.layout());

        let mut messages = vec![format!(
            "{done} {}",
            self.start_again(opened.program(), opened.path())
        )];
        messages.extend(saved.leftovers.iter().map(ToString::to_string));
        Ok(SaveOutcome::Saved {
            file: Box::new(opened.view()),
            messages,
            previous: saved.backup.milliseconds(),
        })
    }

    /// Lets the program read the new file. If it already refused the old one, the changes aren't to blame, and
    /// saving goes on.
    fn check(
        &self,
        program: Program,
        candidate: &Path,
        original: &Path,
    ) -> Result<Checked, String> {
        let outside = self.outside.program(program);
        outside.check_file(candidate).or_else(|error| {
            if outside.check_file(original).is_err() {
                warn!("The file is refused, as it was before");
                Ok(Checked::Right)
            } else {
                Err(error.to_string())
            }
        })
    }

    /// Lets the running program use its new file, and says how that ended.
    fn start_again(&self, program: Program, file: &Path) -> &'static str {
        let started = self.outside.program(program).start_again(file);
        match &started {
            Ok(Started::Failed) => warn!(program = program.name(), "It didn't start again"),
            Err(error) => warn!(%error, program = program.name(), "It can't be started again"),
            Ok(Started::Again | Started::NotRunning) => {}
        }
        messages::about_start(program, &started)
    }
}

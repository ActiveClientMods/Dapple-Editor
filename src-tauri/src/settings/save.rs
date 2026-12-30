//! Reviewing and saving the changes, and what to do when somebody else changed the file.

use std::path::Path;
use std::time::SystemTime;

use document::{Change, Draft, find_changes};
use komorebi::CheckError;
use saving::{CheckCandidate, DiskState, SafeSave, SaveError};
use serde::Serialize;
use serde_json::Value;
use tracing::{info, warn};
use ts_rs::TS;

use super::comparison::compare;
use super::opened_file::OpenedFile;
use super::review::{FoundProblem, Review, mark_new};
use super::settings_edit::{PathStep, to_steps};
use super::settings_file::{SettingChange, SettingsFile};
use super::{HAS_MISTAKE, NOTHING_OPEN, Settings};

/// The sentence for a running komorebi that will use everything.
const READS_AGAIN: &str = "komorebi reads the file again by itself.";

/// How saving ended.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum SaveOutcome {
    /// The file has all changes now.
    Saved {
        /// The file, without changes that wait.
        file: Box<SettingsFile>,
        /// Sentences for the user: what komorebi does now, and what couldn't be tidied up.
        messages: Vec<String>,
        /// The id of the version from before. Restoring it takes this back.
        #[ts(type = "number")]
        previous: u64,
    },
    /// Somebody else changed the file. Nothing was saved, and the user has to choose.
    ChangedOnDisk,
    /// A change has a problem. Nothing was saved, and the review shows it.
    HasProblems,
}

/// How the file on the disk compares with the one that was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FileOnDisk {
    /// It is the same.
    Same,
    /// Somebody else changed it.
    Changed,
    /// It is gone.
    Missing,
}

/// The changes on top of what somebody else wrote.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Reapplied {
    /// The file with the changes that still fit.
    pub file: SettingsFile,
    /// The changes that don't fit any more.
    pub lost: Vec<SettingChange>,
}

impl Settings {
    /// Shows what saving would do.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when nothing can be edited or komorebi can't tell what it
    /// allows.
    pub(super) fn review(&self) -> Result<Review, String> {
        let mut opened = self.lock();
        let draft = opened
            .as_mut()
            .ok_or(NOTHING_OPEN)?
            .draft()
            .ok_or(HAS_MISTAKE)?;
        Ok(Review {
            problems: self.find_problems(draft)?,
            kept_until_restart: self.kept_until_restart(&draft.changes()),
            lines: compare(draft.original().text(), draft.document().text()),
        })
    }

    /// Saves all changes.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user that says what happened to the file.
    pub(super) fn save(&self) -> Result<SaveOutcome, String> {
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        let draft = opened.draft().ok_or(HAS_MISTAKE)?;
        if self.find_problems(draft)?.iter().any(|one| one.is_new) {
            info!("Did not save, as a change has a problem");
            return Ok(SaveOutcome::HasProblems);
        }
        let content = draft.document().to_bytes();
        let path = opened.path().to_owned();
        self.replace(
            opened,
            &content,
            &|candidate| self.check(candidate, &path),
            "Saved.",
        )
    }

    /// Replaces the content of the open file and opens the new one. Changes that wait are gone then.
    ///
    /// The first message for the user starts with `done`.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user that says what happened to the file.
    pub(super) fn replace(
        &self,
        opened: &mut OpenedFile,
        content: &[u8],
        check: CheckCandidate,
        done: &str,
    ) -> Result<SaveOutcome, String> {
        let backups = self.backup_store();
        let safe = SafeSave::new(&*self.files, &backups);
        let saved = match safe.save(opened.file(), content, check, SystemTime::now()) {
            Ok(saved) => saved,
            Err(SaveError::ChangedOnDisk) => {
                info!("Did not save, as somebody else changed the file");
                return Ok(SaveOutcome::ChangedOnDisk);
            }
            Err(error) => {
                warn!("The settings file was not saved");
                return Err(error.to_string());
            }
        };
        info!(bytes = content.len(), "Saved the settings file");

        let before = opened.settings_on_disk();
        *opened = OpenedFile::new(saved.file);
        let versions = before.zip(opened.settings_on_disk());
        let effect = self.bring_to_program(opened.path(), versions.as_ref());
        let mut messages = vec![format!("{done} {effect}").trim_end().to_owned()];
        messages.extend(saved.leftovers.iter().map(ToString::to_string));
        Ok(SaveOutcome::Saved {
            file: Box::new(opened.view()),
            messages,
            previous: saved.backup.milliseconds(),
        })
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
        let state = SafeSave::new(&*self.files, &backups).compare(opened.file());
        Ok(match state.map_err(|error| error.to_string())? {
            DiskState::Same => FileOnDisk::Same,
            DiskState::Changed => FileOnDisk::Changed,
            DiskState::Missing => FileOnDisk::Missing,
        })
    }

    /// Reads the file again and makes the changes in it once more, as far as they fit.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be read or has a mistake now. The
    /// changes are then as before.
    pub(super) fn reapply(&self) -> Result<Reapplied, String> {
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        let newer = self.read(opened.path())?;
        let draft = opened.draft().ok_or(HAS_MISTAKE)?;
        let (moved, lost) = OpenedFile::with_changes_of(draft, newer)?;
        info!(lost = lost.len(), "Moved the changes to the newer file");
        *opened = moved;
        Ok(Reapplied {
            file: opened.view(),
            lost: lost.into_iter().map(SettingChange::from).collect(),
        })
    }

    /// Whether there are changes that would be lost with the file.
    pub fn has_changes(&self) -> bool {
        self.lock()
            .as_mut()
            .and_then(OpenedFile::draft)
            .is_some_and(|draft| draft.is_changed())
    }

    /// Finds all problems, and tells which came with the changes.
    fn find_problems(&self, draft: &Draft) -> Result<Vec<FoundProblem>, String> {
        let find = |settings| {
            let found = self.program.find_problems(&settings);
            found.map_err(|error| error.to_string())
        };
        let now = find(draft.document().value())?;
        if now.is_empty() {
            return Ok(Vec::new());
        }
        Ok(mark_new(now, &find(draft.original().value())?))
    }

    /// Lets komorebi read the new file. If it already refused the old one, the changes aren't to blame,
    /// and saving goes on.
    fn check(&self, candidate: &Path, original: &Path) -> Result<(), String> {
        let refused_before = || {
            matches!(
                self.program.check_file(original),
                Err(CheckError::Refused(_))
            )
        };
        match self.program.check_file(candidate) {
            Err(CheckError::Refused(_)) if refused_before() => {
                warn!("komorebi refuses the settings, as it did before");
                Ok(())
            }
            result => result.map_err(|error| error.to_string()),
        }
    }

    /// The places of settings that komorebi goes on using until it is restarted.
    fn kept_until_restart(&self, changes: &[Change]) -> Vec<Vec<PathStep>> {
        changes
            .iter()
            .filter(|change| self.program.keeps_until_restart(change))
            .map(|change| to_steps(&change.path))
            .collect()
    }

    /// Lets komorebi use the file that was just saved, and says what it does with it. The text is empty if
    /// nobody knows.
    ///
    /// `versions` are the settings before and after, unless one of them has a mistake.
    fn bring_to_program(&self, path: &Path, versions: Option<&(Value, Value)>) -> &'static str {
        match self.program.find() {
            Ok(Some(used)) if is_same_file(&used, path) => {}
            Ok(_) => return "komorebi uses another file, so nothing changes there.",
            Err(_) => {
                warn!("It is unknown which settings file is used");
                return "";
            }
        }
        match self.program.is_running() {
            Ok(true) => {
                let Some((before, after)) = versions else {
                    return READS_AGAIN;
                };
                // The file is saved and komorebi reads it anyway, so a failure only makes it slower
                if let Err(error) = self.program.apply_at_once(before, after) {
                    warn!(%error, "komorebi didn't use the changes at once");
                }
                if self
                    .kept_until_restart(&find_changes(before, after))
                    .is_empty()
                {
                    READS_AGAIN
                } else {
                    "komorebi reads the file again by itself, but some settings only change when you restart it."
                }
            }
            Ok(false) => "komorebi isn't running and uses the settings when it starts.",
            Err(_) => {
                warn!("It is unknown whether komorebi is running");
                ""
            }
        }
    }
}

/// Compares two paths as Windows does, which doesn't tell upper and lower case apart.
pub(super) fn is_same_file(one: &Path, other: &Path) -> bool {
    let normal = |path: &Path| path.to_string_lossy().to_lowercase().replace('/', "\\");
    normal(one) == normal(other)
}

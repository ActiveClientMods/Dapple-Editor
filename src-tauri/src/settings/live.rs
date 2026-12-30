//! Lets komorebi show changes before they are saved.

use std::path::Path;
use std::sync::{MutexGuard, PoisonError};

use komorebi::Live;
use tracing::warn;

use super::Settings;
use super::opened_file::OpenedFile;

impl Settings {
    /// Lets komorebi show the changes that are not saved yet, or what the file says if the user doesn't want
    /// that. Nothing happens when komorebi doesn't run or uses another file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when komorebi refuses something.
    pub(super) fn show_changes(&self) -> Result<(), String> {
        self.show(self.preferences.preferences().shows_changes)
    }

    /// Lets komorebi show again what the file says. The changes stay.
    ///
    /// Nobody waits for this at the end, so a failure is only written to the log.
    pub fn stop_showing_changes(&self) {
        if let Err(reason) = self.show(false) {
            warn!(%reason, "komorebi still shows changes that are not saved");
        }
    }

    /// Lets komorebi show the settings with or without the changes.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when komorebi refuses something.
    fn show(&self, has_changes: bool) -> Result<(), String> {
        // Always the first of the two locks. The second one is free while komorebi works
        let mut live = self.lock_live();
        let Some((path, saved, changed)) = self.lock().as_mut().and_then(OpenedFile::versions)
        else {
            return Ok(());
        };
        let wanted = if has_changes { &changed } else { &saved };
        if *wanted == saved && live.is_empty() {
            return Ok(());
        }
        if !self.is_in_use(&path).map_err(|error| to_sentence(&error))? {
            live.forget();
            return Ok(());
        }
        self.program
            .show_live(&saved, wanted, &mut live)
            .map_err(|error| to_sentence(&error))
    }

    /// Whether the program runs with this file.
    fn is_in_use(&self, path: &Path) -> Result<bool, String> {
        let used = self.program.find().map_err(|error| error.to_string())?;
        if !used.is_some_and(|used| crate::files::is_same_file(&used, path)) {
            return Ok(false);
        }
        self.program.is_running().map_err(|error| error.to_string())
    }

    /// What komorebi shows only for now. Nobody else can use it until the result is dropped.
    fn lock_live(&self) -> MutexGuard<'_, Live> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the user reads when a change isn't shown.
fn to_sentence(reason: &impl ToString) -> String {
    let reason = reason.to_string();
    warn!(%reason, "komorebi doesn't show the changes");
    format!("komorebi doesn't show your changes yet. You can still save them. {reason}")
}

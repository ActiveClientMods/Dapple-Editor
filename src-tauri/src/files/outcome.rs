//! What the window hears about a file on the disk.

use saving::DiskState;
use serde::Serialize;
use ts_rs::TS;

/// How saving ended.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum SaveOutcome<File> {
    /// The file has all changes now.
    Saved {
        /// The file, without changes that wait.
        file: Box<File>,
        /// Sentences for the user: what happens now, and what couldn't be tidied up.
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

impl From<DiskState> for FileOnDisk {
    fn from(state: DiskState) -> Self {
        match state {
            DiskState::Same => Self::Same,
            DiskState::Changed => Self::Changed,
            DiskState::Missing => Self::Missing,
        }
    }
}

/// The changes on top of what somebody else wrote.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Reapplied<File, Lost> {
    /// The file with the changes that still fit.
    pub file: File,
    /// The changes that don't fit any more.
    pub lost: Vec<Lost>,
}

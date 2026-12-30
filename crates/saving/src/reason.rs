//! Says in plain words why Windows refused to do something with a file.

use std::fmt;
use std::io::{self, ErrorKind};

use windows::Win32::Foundation::{
    ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION, ERROR_UNABLE_TO_REMOVE_REPLACED, WIN32_ERROR,
};

/// What Windows reports when another program has a file open. The file is then as it was.
const IN_USE: [WIN32_ERROR; 3] = [
    ERROR_SHARING_VIOLATION,
    ERROR_LOCK_VIOLATION,
    ERROR_UNABLE_TO_REMOVE_REPLACED,
];

/// The cause of a failed file access, with advice. It is written to follow a sentence.
#[derive(Debug)]
pub struct Reason(io::Error);

impl Reason {
    /// The error that Windows reported, for the log.
    #[must_use]
    pub fn error(&self) -> &io::Error {
        &self.0
    }

    /// Whether another program has the file open. It may be done with it in a moment.
    pub(crate) fn is_in_use(&self) -> bool {
        IN_USE
            .iter()
            .any(|code| self.0.raw_os_error() == i32::try_from(code.0).ok())
    }
}

impl From<io::Error> for Reason {
    /// Keeps the error to describe it later.
    fn from(error: io::Error) -> Self {
        Self(error)
    }
}

impl fmt::Display for Reason {
    /// Writes one or two sentences. The texts of Windows aren't used, as they follow the language
    /// of the system.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_in_use() {
            return formatter.write_str("Another program is using it. Close it and try again.");
        }
        match self.0.kind() {
            ErrorKind::PermissionDenied => formatter.write_str(
                "Windows denies access. Check that the file and its folder aren't write-protected.",
            ),
            ErrorKind::NotFound => {
                formatter.write_str("It doesn't exist any more. Check whether it was moved.")
            }
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => {
                formatter.write_str("The disk is full. Free some space and try again.")
            }
            _ => match self.0.raw_os_error() {
                Some(code) => write!(formatter, "Windows reports error {code}. Try again."),
                None => write!(formatter, "The cause is: {}. Try again.", self.0),
            },
        }
    }
}

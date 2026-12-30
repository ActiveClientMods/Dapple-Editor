//! Recording keys that somebody presses.

use std::io;

/// Waits for keys. The tests replace it, as nobody presses keys there.
pub trait KeyRecorder: Send + Sync {
    /// Waits until somebody presses a key together with those that are held, and returns the keys as a script
    /// writes them. Until then, no other program gets any key. The answer is nothing when the window loses the
    /// focus, nobody presses anything for a while, or [`Self::stop`] is called.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when Windows doesn't allow it.
    fn record(&self) -> Result<Option<String>, RecordError>;

    /// Ends a recording. Does nothing if there is none.
    fn stop(&self);
}

/// Why keys can't be recorded.
#[derive(Debug, thiserror::Error)]
pub enum RecordError {
    /// Dapple already waits for keys.
    #[error("Dapple is already waiting for keys. Press them now.")]
    Busy,
    /// Windows refused.
    #[error("Windows doesn't let Dapple record keys. Write them instead. {0}")]
    Refused(io::Error),
}

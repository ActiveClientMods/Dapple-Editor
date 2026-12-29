//! Running another program and waiting for its answer.

use std::ffi::OsStr;
use std::io;
use std::time::Duration;

/// What a program left behind when it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// Whether it ended without a failure.
    pub is_success: bool,
    /// Everything it printed, but not its messages about errors.
    pub output: Vec<u8>,
    /// Its messages about errors.
    pub errors: Vec<u8>,
}

/// Runs programs. The tests replace it to let them answer in every possible way.
pub trait CommandRunner: Send + Sync {
    /// Runs a program and waits until it ends.
    ///
    /// # Errors
    ///
    /// Fails when the program can't be started or takes longer than `limit`. It is then ended.
    fn run(
        &self,
        program: &OsStr,
        arguments: &[&OsStr],
        limit: Duration,
    ) -> Result<Finished, RunError>;
}

/// Why there is no answer from a program.
#[derive(Debug, thiserror::Error)]
pub enum RunError {
    /// There is no such program.
    #[error("the program was not found")]
    NotFound,
    /// It didn't end in time.
    #[error("the program took too long")]
    TooSlow,
    /// Windows couldn't run it.
    #[error("the program could not be run: {0}")]
    Failed(#[from] io::Error),
}

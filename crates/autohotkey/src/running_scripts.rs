//! The scripts that run at the moment.

use std::io;
use std::path::{Path, PathBuf};

/// A script that runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningScript {
    /// Its file.
    pub path: PathBuf,
    /// The `AutoHotkey` that runs it.
    pub program: PathBuf,
    /// The number of its process. It is another one after each start.
    pub process: u32,
}

/// Finds and starts scripts. The tests replace it, so that no real script is touched.
pub trait RunningScripts: Send + Sync {
    /// Lists all scripts for version 2 that run.
    ///
    /// # Errors
    ///
    /// Fails when Windows doesn't tell.
    fn list(&self) -> io::Result<Vec<RunningScript>>;

    /// Starts a script in the place of the one that runs from the same file. It doesn't wait for anything.
    ///
    /// # Errors
    ///
    /// Fails when Windows can't start the program.
    fn start_again(&self, program: &Path, script: &Path) -> io::Result<()>;
}

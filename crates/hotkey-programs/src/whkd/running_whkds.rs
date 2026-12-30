//! The `whkd` that runs at the moment.

use std::io;
use std::path::{Path, PathBuf};

/// A `whkd` that runs. There can be several.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningWhkd {
    /// The program.
    pub program: PathBuf,
    /// The file that it was started with. Without one, it uses the one in the usual place.
    pub file: Option<PathBuf>,
    /// The number of its process.
    pub process: u32,
}

/// Finds, starts and ends `whkd`. The tests replace it, so that no real one is touched.
pub trait RunningWhkds: Send + Sync {
    /// Lists all that run.
    ///
    /// # Errors
    ///
    /// Fails when Windows doesn't tell.
    fn list(&self) -> io::Result<Vec<RunningWhkd>>;

    /// Starts one with a file and without a window. Returns the number of its process at once, also if it ends
    /// right away.
    ///
    /// # Errors
    ///
    /// Fails when Windows can't start the program.
    fn start(&self, program: &Path, file: &Path) -> io::Result<u32>;

    /// Ends one.
    ///
    /// # Errors
    ///
    /// Fails when Windows doesn't allow it, for example because it runs as an administrator.
    fn end(&self, process: u32) -> io::Result<()>;
}

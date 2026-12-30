//! A computer on which no program for hotkeys runs. Builds for development believe that this is one.

use std::io;
use std::path::Path;

use hotkey_programs::{RunningScript, RunningScripts, RunningWhkd, RunningWhkds};

/// Nothing runs, and nothing can be started or ended.
pub struct NothingRuns;

impl RunningScripts for NothingRuns {
    fn list(&self) -> io::Result<Vec<RunningScript>> {
        Ok(Vec::new())
    }

    fn start_again(&self, _: &Path, _: &Path) -> io::Result<()> {
        Ok(())
    }
}

impl RunningWhkds for NothingRuns {
    fn list(&self) -> io::Result<Vec<RunningWhkd>> {
        Ok(Vec::new())
    }

    fn start(&self, _: &Path, _: &Path) -> io::Result<u32> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn end(&self, _: u32) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

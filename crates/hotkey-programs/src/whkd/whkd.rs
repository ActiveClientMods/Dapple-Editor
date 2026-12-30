//! Finds the file of `whkd` and lets it use a new one.

use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use saving::FileSystem;

use super::running_whkds::{RunningWhkd, RunningWhkds};
use crate::hotkey_program::{
    Checked, FoundFile, HotkeyProgram, ScriptError, Started, is_same_file,
};

/// How long a new one has to run until it surely accepted its file. It ends after a moment if it doesn't.
const PROOF: Duration = Duration::from_millis(800);

/// How long to wait before looking again whether it runs.
const PAUSE: Duration = Duration::from_millis(50);

/// The program `whkd`.
pub struct Whkd {
    /// The file that it uses when nobody names another one.
    usual: Option<PathBuf>,
    /// Looks whether that file exists.
    files: Box<dyn FileSystem>,
    /// Knows what is running.
    running: Box<dyn RunningWhkds>,
}

impl Whkd {
    /// Looks for the file at `usual`, and uses the others for everything outside of this process.
    #[must_use]
    pub fn new(
        usual: Option<PathBuf>,
        files: Box<dyn FileSystem>,
        running: Box<dyn RunningWhkds>,
    ) -> Self {
        Self {
            usual,
            files,
            running,
        }
    }

    /// The file that a running one uses.
    fn file_of<'file>(&'file self, one: &'file RunningWhkd) -> Option<&'file PathBuf> {
        one.file.as_ref().or(self.usual.as_ref())
    }

    /// Whether a new one goes on for long enough.
    fn does_stay(&self, process: u32) -> io::Result<bool> {
        let start = Instant::now();
        while start.elapsed() < PROOF {
            thread::sleep(PAUSE);
            if self
                .running
                .list()?
                .iter()
                .all(|one| one.process != process)
            {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl HotkeyProgram for Whkd {
    fn find(&self) -> io::Result<Option<FoundFile>> {
        let does_exist = |path: &&PathBuf| self.files.read(path).is_ok();
        let running = self.running.list()?;
        let used = running.iter().filter_map(|one| self.file_of(one));
        let found = |path: &PathBuf, is_running| FoundFile {
            path: path.clone(),
            is_running,
        };
        Ok(used
            .clone()
            .find(does_exist)
            .map(|path| found(path, true))
            .or_else(|| {
                let usual = self.usual.as_ref().filter(does_exist);
                usual.map(|path| found(path, false))
            }))
    }

    fn check_file(&self, _: &Path) -> Result<Checked, ScriptError> {
        Ok(Checked::NotNeeded)
    }

    /// The new one starts before the old one ends. So there are always hotkeys, also if the new one doesn't
    /// accept its file.
    fn start_again(&self, file: &Path) -> io::Result<Started> {
        let mut old = self.running.list()?;
        old.retain(|one| self.file_of(one).is_some_and(|own| is_same_file(own, file)));
        let Some(first) = old.first() else {
            return Ok(Started::NotRunning);
        };
        let new = self.running.start(&first.program, file)?;
        if !self.does_stay(new)? {
            return Ok(Started::Failed);
        }
        for one in &old {
            if let Err(error) = self.running.end(one.process) {
                // Two of them would do everything twice
                self.running.end(new)?;
                return Err(error);
            }
        }
        Ok(Started::Again)
    }
}

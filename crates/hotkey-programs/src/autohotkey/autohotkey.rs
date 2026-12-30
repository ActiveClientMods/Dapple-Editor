//! Finds, checks and starts scripts.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use programs::{CommandRunner, RunError};
use saving::FileSystem;

use super::running_scripts::{RunningScript, RunningScripts};
use crate::hotkey_program::{
    Checked, FoundFile, HotkeyProgram, ScriptError, Started, is_same_file,
};

/// The usual name of a script for komorebi.
const USUAL_NAME: &str = "komorebi.ahk";

/// How long `AutoHotkey` may take to read a script.
const LIMIT: Duration = Duration::from_secs(5);

/// How long a script may take until it runs again.
const START_LIMIT: Duration = Duration::from_secs(3);

/// How long to wait before looking again whether it runs.
const PAUSE: Duration = Duration::from_millis(50);

/// What `AutoHotkey` writes between the place and the text of a mistake.
const BEFORE_MISTAKE: &str = ") : ==> ";

/// Where `AutoHotkey` and its scripts can be on this computer.
#[derive(Debug, Clone, Default)]
pub struct Places {
    /// Folders in which `AutoHotkey` 2 can be installed.
    pub programs: Vec<PathBuf>,
    /// Folders in which people put the script for komorebi, the most usual one first.
    pub scripts: Vec<PathBuf>,
}

/// The program `AutoHotkey`, version 2.
pub struct AutoHotkey {
    /// Where things can be.
    places: Places,
    /// Reads scripts to see whether they are about komorebi.
    files: Box<dyn FileSystem>,
    /// Runs the program to check scripts.
    runner: Arc<dyn CommandRunner>,
    /// Knows what is running.
    running: Box<dyn RunningScripts>,
}

impl AutoHotkey {
    /// Looks in these places, and uses the others for everything outside of this process.
    #[must_use]
    pub fn new(
        places: Places,
        files: Box<dyn FileSystem>,
        runner: Arc<dyn CommandRunner>,
        running: Box<dyn RunningScripts>,
    ) -> Self {
        Self {
            places,
            files,
            runner,
            running,
        }
    }

    /// The installed programs that can check a script, the best one first.
    fn programs(&self) -> Vec<PathBuf> {
        // The one that already runs something is surely right. It can have a variant that Windows starts only
        // under special conditions, so the usual one next to it is taken
        let running = self.running.list().unwrap_or_default();
        let folders = running.iter().filter_map(|script| script.program.parent());
        folders
            .chain(self.places.programs.iter().map(PathBuf::as_path))
            .flat_map(|folder| {
                ["AutoHotkey64.exe", "AutoHotkey32.exe"].map(|name| folder.join(name))
            })
            .collect()
    }

    /// Finds a script among those that run.
    fn find_running(&self, script: &Path) -> io::Result<Option<RunningScript>> {
        let mut running = self.running.list()?.into_iter();
        Ok(running.find(|one| is_same_file(&one.path, script)))
    }

    /// Whether a script runs `komorebic`.
    fn is_about_komorebi(&self, script: &Path) -> bool {
        let content = self.files.read(script).unwrap_or_default();
        String::from_utf8_lossy(&content)
            .to_lowercase()
            .contains("komorebic")
    }
}

impl HotkeyProgram for AutoHotkey {
    fn find(&self) -> io::Result<Option<FoundFile>> {
        let usual: Vec<PathBuf> = self
            .places
            .scripts
            .iter()
            .map(|folder| folder.join(USUAL_NAME))
            .filter(|path| self.files.read(path).is_ok())
            .collect();
        let found = |path, is_running| FoundFile { path, is_running };
        let running = self.running.list()?;
        let is_running = |path: &&PathBuf| running.iter().any(|one| is_same_file(&one.path, path));
        if let Some(path) = usual.iter().find(is_running) {
            return Ok(Some(found(path.clone(), true)));
        }
        let mut paths = running.into_iter().map(|one| one.path);
        let used = paths.find(|path| self.is_about_komorebi(path));
        Ok(used
            .map(|path| found(path, true))
            .or_else(|| usual.into_iter().next().map(|path| found(path, false))))
    }

    fn check_file(&self, script: &Path) -> Result<Checked, ScriptError> {
        let arguments = [
            OsStr::new("/ErrorStdOut=utf-8"),
            OsStr::new("/validate"),
            script.as_os_str(),
        ];
        for program in self.programs() {
            match self.runner.run(program.as_os_str(), &arguments, LIMIT) {
                Ok(finished) if finished.is_success => return Ok(Checked::Right),
                Ok(finished) => {
                    let printed = [finished.output, finished.errors].concat();
                    return Err(read_mistake(&String::from_utf8_lossy(&printed), script));
                }
                Err(RunError::NotFound) => {}
                Err(error) => return Err(ScriptError::NoAnswer(error)),
            }
        }
        Ok(Checked::Unknown)
    }

    fn start_again(&self, script: &Path) -> io::Result<Started> {
        let Some(old) = self.find_running(script)? else {
            return Ok(Started::NotRunning);
        };
        self.running.start_again(&old.program, &old.path)?;
        let start = Instant::now();
        while start.elapsed() < START_LIMIT {
            if let Some(new) = self.find_running(script)?
                && new.process != old.process
            {
                return Ok(Started::Again);
            }
            thread::sleep(PAUSE);
        }
        Ok(Started::Failed)
    }
}

/// Reads the first mistake that `AutoHotkey` prints, such as `C:\my.ahk (2) : ==> Missing ")"`.
fn read_mistake(printed: &str, script: &Path) -> ScriptError {
    let mistake = printed.lines().find_map(|line| {
        let (place, text) = line.split_once(BEFORE_MISTAKE)?;
        let (file, number) = place.rsplit_once(" (")?;
        Some((file, number.parse().ok()?, text.trim()))
    });
    let Some((file, line, text)) = mistake else {
        return ScriptError::Refused;
    };
    // The text ends with a point or not, and the sentence around it has one
    let text = text.trim_end_matches('.').to_owned();
    if is_same_file(Path::new(file), script) {
        ScriptError::Mistake { line, text }
    } else {
        ScriptError::MistakeElsewhere {
            file: file.into(),
            line,
            text,
        }
    }
}

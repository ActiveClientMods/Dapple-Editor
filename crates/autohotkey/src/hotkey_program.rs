//! What Dapple needs from the program that runs the hotkeys.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use programs::{CommandRunner, RunError};
use saving::FileSystem;

use crate::running_scripts::{RunningScript, RunningScripts};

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

/// Whether somebody could look for mistakes in a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checked {
    /// It has none.
    Right,
    /// Nobody knows, as `AutoHotkey` wasn't found.
    Unknown,
}

/// What a running script does after its file was saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Started {
    /// It was started again and uses the new file.
    Again,
    /// It isn't running, so nothing was started.
    NotRunning,
    /// It goes on with the old hotkeys, as it couldn't be started again.
    Failed,
}

/// A program with hotkeys in a file. The app knows nothing else about it.
pub trait HotkeyProgram: Send + Sync {
    /// Finds the script that runs komorebi, or nothing if there is none in the usual places.
    ///
    /// # Errors
    ///
    /// Fails when Windows doesn't tell which scripts run.
    fn find(&self) -> io::Result<Option<PathBuf>>;

    /// Lets the program read a script without running it.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the script has a mistake or the program can't tell.
    fn check_file(&self, script: &Path) -> Result<Checked, ScriptError>;

    /// Starts a script again if it is running, so that it uses its new file.
    ///
    /// # Errors
    ///
    /// Fails when Windows doesn't tell which scripts run, or can't start one.
    fn start_again(&self, script: &Path) -> io::Result<Started>;
}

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
    fn find(&self) -> io::Result<Option<PathBuf>> {
        let usual: Vec<PathBuf> = self
            .places
            .scripts
            .iter()
            .map(|folder| folder.join(USUAL_NAME))
            .filter(|path| self.files.read(path).is_ok())
            .collect();
        let running = self.running.list()?;
        let is_running = |path: &&PathBuf| running.iter().any(|one| is_same_file(&one.path, path));
        if let Some(path) = usual.iter().find(is_running) {
            return Ok(Some(path.clone()));
        }
        let mut paths = running.into_iter().map(|one| one.path);
        let used = paths.find(|path| self.is_about_komorebi(path));
        Ok(used.or_else(|| usual.into_iter().next()))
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

/// Compares two paths as Windows does, which doesn't tell upper and lower case apart.
fn is_same_file(one: &Path, other: &Path) -> bool {
    let normal = |path: &Path| path.to_string_lossy().to_lowercase().replace('/', "\\");
    normal(one) == normal(other)
}

/// Why a script can't be used.
#[derive(Debug, thiserror::Error)]
pub enum ScriptError {
    /// It has a mistake.
    #[error("AutoHotkey found a mistake in line {line}: {text}. Correct it or undo your change.")]
    Mistake {
        /// The line, counted from 1.
        line: usize,
        /// What is wrong, in the words of `AutoHotkey`.
        text: String,
    },
    /// A file that it includes has one.
    #[error(
        "AutoHotkey found a mistake in \"{file}\", line {line}: {text}. Correct it in a text editor."
    )]
    MistakeElsewhere {
        /// The other file.
        file: PathBuf,
        /// The line, counted from 1.
        line: usize,
        /// What is wrong, in the words of `AutoHotkey`.
        text: String,
    },
    /// `AutoHotkey` refuses it and nobody understands why.
    #[error(
        "AutoHotkey refuses the script, but doesn't say why. Undo your last change and try again."
    )]
    Refused,
    /// `AutoHotkey` didn't answer.
    #[error("AutoHotkey can't check the script, as {0}. Try again.")]
    NoAnswer(RunError),
}

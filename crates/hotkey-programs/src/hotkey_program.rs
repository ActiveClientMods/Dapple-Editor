//! What Dapple needs from a program that runs hotkeys.

use std::io;
use std::path::{Path, PathBuf};

use programs::RunError;

/// Whether somebody could look for mistakes in a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checked {
    /// It has none.
    Right,
    /// Nobody knows, as the program wasn't found.
    Unknown,
    /// The program can't tell. Dapple itself looked for mistakes when it read the file.
    NotNeeded,
}

/// A file with hotkeys that somebody uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundFile {
    /// Where it is.
    pub path: PathBuf,
    /// Whether it runs now.
    pub is_running: bool,
}

/// What a running program does after its file was saved.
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
    /// Finds the file with the hotkeys for komorebi, or nothing if there is none in the usual places.
    ///
    /// # Errors
    ///
    /// Fails when Windows doesn't tell what runs.
    fn find(&self) -> io::Result<Option<FoundFile>>;

    /// Lets the program read a file without running it.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file has a mistake or the program doesn't answer.
    fn check_file(&self, file: &Path) -> Result<Checked, ScriptError>;

    /// Starts the program again if it runs this file, so that it uses the new content.
    ///
    /// # Errors
    ///
    /// Fails when Windows doesn't tell what runs, or can't start the program.
    fn start_again(&self, file: &Path) -> io::Result<Started>;
}

/// Compares two paths as Windows does, which doesn't tell upper and lower case apart.
pub fn is_same_file(one: &Path, other: &Path) -> bool {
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

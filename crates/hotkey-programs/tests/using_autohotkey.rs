//! Tests with invented scripts and an invented `AutoHotkey`. No real script is found or started.

#![allow(clippy::unwrap_used, reason = "a wrong start should stop the test")]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hotkey_programs::{
    AutoHotkey, Checked, FoundFile, HotkeyProgram, Places, RunningScript, RunningScripts, Started,
};
use programs::{CommandRunner, Finished, RunError};
use saving::WindowsFiles;
use tempfile::{TempDir, tempdir};

/// An invented program that is only in one folder and always answers the same.
struct FakeProgram {
    /// Where it is.
    path: PathBuf,
    /// Whether it accepts every script.
    is_success: bool,
    /// What it prints.
    printed: String,
    /// The arguments of each call.
    calls: Arc<Mutex<Vec<Vec<OsString>>>>,
}

impl CommandRunner for FakeProgram {
    fn run(
        &self,
        program: &OsStr,
        arguments: &[&OsStr],
        _: Duration,
    ) -> Result<Finished, RunError> {
        if Path::new(program) != self.path {
            return Err(RunError::NotFound);
        }
        let arguments = arguments.iter().map(|&one| one.to_owned()).collect();
        self.calls.lock().unwrap().push(arguments);
        Ok(Finished {
            is_success: self.is_success,
            output: self.printed.clone().into_bytes(),
            errors: Vec::new(),
        })
    }
}

/// Invented scripts that run.
struct FakeRunning {
    /// The scripts.
    scripts: Mutex<Vec<RunningScript>>,
    /// Whether a script gets a new process when it is started again.
    does_start: bool,
}

impl RunningScripts for FakeRunning {
    fn list(&self) -> io::Result<Vec<RunningScript>> {
        Ok(self.scripts.lock().unwrap().clone())
    }

    fn start_again(&self, _: &Path, script: &Path) -> io::Result<()> {
        if self.does_start {
            let mut scripts = self.scripts.lock().unwrap();
            scripts
                .iter_mut()
                .filter(|one| one.path == script)
                .for_each(|one| one.process += 1);
        }
        Ok(())
    }
}

/// A folder with invented scripts and what happens around them.
struct Place {
    /// The folder. It is removed at the end of the test.
    folder: TempDir,
    /// The paths of the scripts that run.
    running: Vec<PathBuf>,
    /// What the program prints about a mistake. Without one, it accepts every script.
    mistake: Option<String>,
    /// Whether scripts start again when they should.
    does_start: bool,
    /// The arguments of each call of the program.
    calls: Arc<Mutex<Vec<Vec<OsString>>>>,
}

impl Place {
    /// A folder without a script.
    fn new() -> Self {
        Self {
            folder: tempdir().unwrap(),
            running: Vec::new(),
            mistake: None,
            does_start: true,
            calls: Arc::default(),
        }
    }

    /// Writes a script and returns its path.
    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.folder.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    /// The invented `AutoHotkey` in this folder, found by its installation or by what runs.
    fn program(&self) -> AutoHotkey {
        let path = self.folder.path().join("v2").join("AutoHotkey64.exe");
        let script = |script: &PathBuf| RunningScript {
            path: script.clone(),
            program: path.with_file_name("AutoHotkey64_UIA.exe"),
            process: 7,
        };
        let running = FakeRunning {
            scripts: Mutex::new(self.running.iter().map(script).collect()),
            does_start: self.does_start,
        };
        let runner = FakeProgram {
            path,
            is_success: self.mistake.is_none(),
            printed: self.mistake.clone().unwrap_or_default(),
            calls: Arc::clone(&self.calls),
        };
        let places = Places {
            programs: vec![
                self.folder.path().join("nothing"),
                self.folder.path().join("v2"),
            ],
            scripts: vec![
                self.folder.path().join("config"),
                self.folder.path().join("home"),
            ],
        };
        AutoHotkey::new(
            places,
            Box::new(WindowsFiles),
            Arc::new(runner),
            Box::new(running),
        )
    }
}

/// Looking for the script.
mod given_scripts_in_several_places {
    use super::*;

    /// A script that was found, and whether it runs.
    fn found(path: PathBuf, is_running: bool) -> Option<FoundFile> {
        Some(FoundFile { path, is_running })
    }

    #[test]
    fn when_none_runs_then_the_first_usual_place_counts() {
        let place = Place::new();
        assert_eq!(place.program().find().unwrap(), None);
        let home = place.write("home/komorebi.ahk", "");
        assert_eq!(place.program().find().unwrap(), found(home, false));
        let config = place.write("config/komorebi.ahk", "");
        assert_eq!(place.program().find().unwrap(), found(config, false));
    }

    #[test]
    fn when_one_of_them_runs_then_that_one_counts() {
        let mut place = Place::new();
        place.write("config/komorebi.ahk", "");
        let home = place.write("home/komorebi.ahk", "");
        place.running = vec![home.to_str().unwrap().to_uppercase().into()];
        assert_eq!(place.program().find().unwrap(), found(home, true));
    }

    #[test]
    fn when_a_script_with_another_name_runs_then_it_only_counts_if_it_is_about_komorebi() {
        let mut place = Place::new();
        let usual = place.write("config/komorebi.ahk", "");
        let other = place.write("other.ahk", "!a::Beep()");
        place.running = vec![other];
        assert_eq!(place.program().find().unwrap(), found(usual, false));
        let mine = place.write("mine.ahk", "!a::Run(\"Komorebic.exe stop\")");
        place.running.push(mine.clone());
        assert_eq!(place.program().find().unwrap(), found(mine, true));
    }
}

/// Looking for mistakes.
mod given_a_script_to_check {
    use super::*;

    #[test]
    fn when_it_is_right_then_it_was_only_read() {
        let place = Place::new();
        let script = place.write("a.ahk", "");
        assert_eq!(place.program().check_file(&script).unwrap(), Checked::Right);
        let calls = place.calls.lock().unwrap().clone();
        assert_eq!(
            calls,
            [[
                OsStr::new("/ErrorStdOut=utf-8"),
                OsStr::new("/validate"),
                script.as_os_str()
            ]]
        );
    }

    #[test]
    fn when_it_has_a_mistake_then_a_sentence_names_the_line() {
        let mut place = Place::new();
        let script = place.write("a (1).ahk", "");
        let printed = format!(
            "{} (12) : ==> Missing \")\"\r\n     Specifically: x\r\n",
            script.display()
        );
        place.mistake = Some(printed);
        let error = place.program().check_file(&script).unwrap_err().to_string();
        assert_eq!(
            error,
            "AutoHotkey found a mistake in line 12: Missing \")\". Correct it or undo your change."
        );
    }

    #[test]
    fn when_the_mistake_is_in_another_file_then_the_sentence_names_it() {
        let mut place = Place::new();
        place.mistake = Some("C:\\other.ahk (3) : ==> Invalid hotkey.\n".to_owned());
        let error = place
            .program()
            .check_file(Path::new("C:\\a.ahk"))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("\"C:\\other.ahk\", line 3: Invalid hotkey. Correct"),
            "{error}"
        );
    }

    #[test]
    fn when_nobody_understands_the_answer_then_it_is_still_a_sentence() {
        let mut place = Place::new();
        place.mistake = Some("?".to_owned());
        let error = place
            .program()
            .check_file(Path::new("C:\\a.ahk"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("doesn't say why"), "{error}");
    }

    #[test]
    fn when_autohotkey_is_not_installed_then_nobody_knows() {
        let place = Place::new();
        let running = FakeRunning {
            scripts: Mutex::default(),
            does_start: true,
        };
        let runner = FakeProgram {
            path: "C:\\nowhere".into(),
            is_success: true,
            printed: String::new(),
            calls: Arc::default(),
        };
        let program = AutoHotkey::new(
            Places {
                programs: vec![place.folder.path().into()],
                scripts: Vec::new(),
            },
            Box::new(WindowsFiles),
            Arc::new(runner),
            Box::new(running),
        );
        assert_eq!(
            program.check_file(Path::new("C:\\a.ahk")).unwrap(),
            Checked::Unknown
        );
    }
}

/// A script with a new file.
mod given_a_script_that_was_saved {
    use super::*;

    #[test]
    fn when_it_runs_then_it_starts_again() {
        let mut place = Place::new();
        let script = place.write("a.ahk", "");
        place.running = vec![script.clone()];
        assert_eq!(
            place.program().start_again(&script).unwrap(),
            Started::Again
        );
    }

    #[test]
    fn when_it_does_not_run_then_nothing_starts() {
        let mut place = Place::new();
        place.running = vec![place.write("other.ahk", "")];
        let script = place.write("a.ahk", "");
        assert_eq!(
            place.program().start_again(&script).unwrap(),
            Started::NotRunning
        );
    }

    #[test]
    fn when_the_old_one_goes_on_then_the_answer_says_so() {
        let mut place = Place::new();
        place.does_start = false;
        let script = place.write("a.ahk", "");
        place.running = vec![script.clone()];
        assert_eq!(
            place.program().start_again(&script).unwrap(),
            Started::Failed
        );
    }
}

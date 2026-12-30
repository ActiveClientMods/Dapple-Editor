//! Tests with invented files and an invented `whkd`. No real one is found, started or ended.

#![allow(clippy::unwrap_used, reason = "a wrong start should stop the test")]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use hotkey_programs::{
    Checked, FoundFile, HotkeyProgram, RunningWhkd, RunningWhkds, Started, Whkd,
};
use saving::WindowsFiles;
use tempfile::{TempDir, tempdir};

/// What runs on the invented computer.
#[derive(Default)]
struct Computer {
    /// Every `whkd` that runs.
    running: Vec<RunningWhkd>,
    /// Everything that was started or ended, in its order.
    steps: Vec<String>,
}

/// An invented `whkd`. It ends right away if its file has the word "wrong".
struct FakeWhkds {
    /// What runs.
    computer: Arc<Mutex<Computer>>,
    /// The process that nobody may end.
    protected: Option<u32>,
}

impl RunningWhkds for FakeWhkds {
    fn list(&self) -> io::Result<Vec<RunningWhkd>> {
        Ok(self.computer.lock().unwrap().running.clone())
    }

    fn start(&self, program: &Path, file: &Path) -> io::Result<u32> {
        let mut computer = self.computer.lock().unwrap();
        let process = 100;
        computer.steps.push(format!("start {process}"));
        if !fs::read_to_string(file)?.contains("wrong") {
            computer.running.push(RunningWhkd {
                program: program.into(),
                file: Some(file.into()),
                process,
            });
        }
        Ok(process)
    }

    fn end(&self, process: u32) -> io::Result<()> {
        let mut computer = self.computer.lock().unwrap();
        if self.protected == Some(process) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        computer.steps.push(format!("end {process}"));
        computer.running.retain(|one| one.process != process);
        Ok(())
    }
}

/// A folder with invented files and what happens around them.
struct Place {
    /// The folder. It is removed at the end of the test.
    folder: TempDir,
    /// What runs.
    computer: Arc<Mutex<Computer>>,
    /// The process that nobody may end.
    protected: Option<u32>,
}

impl Place {
    /// A folder without a file.
    fn new() -> Self {
        Self {
            folder: tempdir().unwrap(),
            computer: Arc::default(),
            protected: None,
        }
    }

    /// Writes a file and returns its path.
    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.folder.path().join(name);
        fs::write(&path, text).unwrap();
        path
    }

    /// Lets a `whkd` run.
    fn run(&self, process: u32, file: Option<PathBuf>) {
        self.computer.lock().unwrap().running.push(RunningWhkd {
            program: "C:\\whkd.exe".into(),
            file,
            process,
        });
    }

    /// The invented program. Its usual file is `whkdrc` in this folder.
    fn program(&self) -> Whkd {
        let running = FakeWhkds {
            computer: Arc::clone(&self.computer),
            protected: self.protected,
        };
        let usual = self.folder.path().join("whkdrc");
        Whkd::new(Some(usual), Box::new(WindowsFiles), Box::new(running))
    }

    /// What was started and ended.
    fn steps(&self) -> Vec<String> {
        self.computer.lock().unwrap().steps.clone()
    }
}

/// Looking for the file.
mod given_files_in_several_places {
    use super::*;

    /// A file that was found, and whether it runs.
    fn found(path: &Path, is_running: bool) -> Option<FoundFile> {
        let path = path.to_owned();
        Some(FoundFile { path, is_running })
    }

    #[test]
    fn when_none_runs_then_the_usual_one_counts_if_it_exists() {
        let place = Place::new();
        assert_eq!(place.program().find().unwrap(), None);
        let usual = place.write("whkdrc", "");
        assert_eq!(place.program().find().unwrap(), found(&usual, false));
    }

    #[test]
    fn when_one_runs_then_its_file_counts() {
        let place = Place::new();
        let usual = place.write("whkdrc", "");
        place.run(1, None);
        assert_eq!(place.program().find().unwrap(), found(&usual, true));
        let place = Place::new();
        place.write("whkdrc", "");
        let other = place.write("other", "");
        place.run(1, Some(other.clone()));
        assert_eq!(place.program().find().unwrap(), found(&other, true));
    }

    #[test]
    fn when_the_file_of_a_running_one_is_gone_then_the_usual_one_counts() {
        let place = Place::new();
        let usual = place.write("whkdrc", "");
        place.run(1, Some(place.folder.path().join("gone")));
        assert_eq!(place.program().find().unwrap(), found(&usual, false));
    }

    #[test]
    fn when_a_file_is_checked_then_nobody_is_asked() {
        let place = Place::new();
        let checked = place.program().check_file(Path::new("C:\\a"));
        assert_eq!(checked.unwrap(), Checked::NotNeeded);
    }
}

/// A file with new content.
mod given_a_file_that_was_saved {
    use super::*;

    #[test]
    fn when_it_runs_then_the_new_one_starts_before_the_old_ones_end() {
        let place = Place::new();
        let usual = place.write("whkdrc", "");
        place.run(1, None);
        place.run(2, Some(usual.to_str().unwrap().to_uppercase().into()));
        place.run(3, Some(place.write("other", "")));
        let started = place.program().start_again(&usual).unwrap();
        assert_eq!(started, Started::Again);
        assert_eq!(place.steps(), ["start 100", "end 1", "end 2"]);
    }

    #[test]
    fn when_it_does_not_run_then_nothing_starts() {
        let place = Place::new();
        let usual = place.write("whkdrc", "");
        place.run(3, Some(place.write("other", "")));
        let started = place.program().start_again(&usual).unwrap();
        assert_eq!(started, Started::NotRunning);
        assert_eq!(place.steps(), [""; 0]);
    }

    #[test]
    fn when_the_new_one_does_not_accept_it_then_the_old_one_goes_on() {
        let place = Place::new();
        let usual = place.write("whkdrc", "wrong");
        place.run(1, None);
        let started = place.program().start_again(&usual).unwrap();
        assert_eq!(started, Started::Failed);
        assert_eq!(place.steps(), ["start 100"]);
    }

    #[test]
    fn when_the_old_one_cannot_be_ended_then_only_it_goes_on() {
        let mut place = Place::new();
        place.protected = Some(1);
        let usual = place.write("whkdrc", "");
        place.run(1, None);
        place.program().start_again(&usual).unwrap_err();
        assert_eq!(place.steps(), ["start 100", "end 100"]);
    }
}

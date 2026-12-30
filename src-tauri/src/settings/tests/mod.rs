//! Tests with invented files on the real disk, and an invented program.

mod checking;
mod editing;
mod keeping_changes;
mod live;
mod preferring;
mod profiles;
mod restoring;
mod saving_changes;

use std::fs;
use std::path::{Path, PathBuf};

use document::{Change, ValuePath};
use komorebi::{CheckError, DescribeError, FindError, KomorebicError, SettingsProgram};
use saving::WindowsFiles;
use schema::{Problem, Setting};
use serde_json::{Value, json};
use tempfile::{TempDir, tempdir};

use super::settings_edit::PathStep;
use super::*;

/// An invented program. It has a problem with a negative width, doesn't know the name "a", and refuses a file with "refuse me".
struct FakeProgram {
    /// The file that it uses.
    used: Option<PathBuf>,
    /// Whether it runs.
    is_running: bool,
    /// The settings from before and after, for each time that it should use new ones at once.
    applied: Arc<Mutex<Vec<(Value, Value)>>>,
    /// The settings that it should show before they are saved.
    shown: Arc<Mutex<Vec<Value>>>,
}

impl SettingsProgram for FakeProgram {
    fn find(&self) -> Result<Option<PathBuf>, FindError> {
        Ok(self.used.clone())
    }

    fn describe(&self) -> Result<Vec<Setting>, DescribeError> {
        Ok(Vec::new())
    }

    fn find_problems(&self, settings: &Value) -> Result<Vec<Problem>, DescribeError> {
        let is_wrong = settings["border_width"].as_i64().is_some_and(|it| it < 0);
        let problem = Problem {
            path: ValuePath::new(vec!["border_width".into()]),
            message: "Too small.".to_owned(),
        };
        Ok(is_wrong.then_some(problem).into_iter().collect())
    }

    fn find_hints(&self, settings: &Value) -> Result<Vec<Problem>, DescribeError> {
        let is_unknown = settings.get("a").is_some();
        let hint = Problem {
            path: ValuePath::new(vec!["a".into()]),
            message: "Nobody knows it.".to_owned(),
        };
        Ok(is_unknown.then_some(hint).into_iter().collect())
    }

    fn version(&self) -> Result<String, KomorebicError> {
        Ok("1.2.3".to_owned())
    }

    fn check_file(&self, file: &Path) -> Result<(), CheckError> {
        if fs::read_to_string(file).unwrap().contains("refuse me") {
            return Err(CheckError::Refused("I said so".to_owned()));
        }
        Ok(())
    }

    fn keeps_until_restart(&self, change: &Change) -> bool {
        change.after.is_none()
    }

    fn apply_at_once(&self, before: &Value, after: &Value) -> Result<(), KomorebicError> {
        let versions = (before.clone(), after.clone());
        self.applied.lock().unwrap().push(versions);
        // The app must get along with a refusal
        Err(KomorebicError::Failed { command: "border" })
    }

    fn show_live(&self, _: &Value, wanted: &Value, _: &mut Live) -> Result<(), KomorebicError> {
        if wanted["border_width"] == 13 {
            return Err(KomorebicError::Failed {
                command: "border-width",
            });
        }
        self.shown.lock().unwrap().push(wanted.clone());
        Ok(())
    }

    fn is_running(&self) -> Result<bool, KomorebicError> {
        Ok(self.is_running)
    }

    fn monitors(&self) -> Result<Option<Vec<Monitor>>, KomorebicError> {
        Ok(None)
    }

    fn windows(&self) -> Result<Option<Vec<OpenWindow>>, KomorebicError> {
        Ok(self.is_running.then(Vec::new))
    }

    fn unmeasured_version(&self) -> Result<Option<String>, KomorebicError> {
        Ok(None)
    }
}

/// A folder with a settings file that the program uses.
struct Place {
    /// The folder. It is removed at the end of the test.
    folder: TempDir,
    /// The file.
    path: PathBuf,
    /// What the program got to use at once.
    applied: Arc<Mutex<Vec<(Value, Value)>>>,
    /// What the program should show before it is saved.
    shown: Arc<Mutex<Vec<Value>>>,
}

impl Place {
    /// Writes the file.
    fn with(text: &str) -> Self {
        let folder = tempdir().unwrap();
        let path = folder.path().join("komorebi.json");
        fs::write(&path, text).unwrap();
        Self {
            folder,
            path,
            applied: Arc::default(),
            shown: Arc::default(),
        }
    }

    /// Opens the file. The program uses it and runs.
    fn open(&self) -> Settings {
        let settings = self.settings(Some(self.path.clone()), true);
        settings.open(&self.path).unwrap();
        settings
    }

    /// Settings without an open file.
    fn settings(&self, used: Option<PathBuf>, is_running: bool) -> Settings {
        let program = FakeProgram {
            used,
            is_running,
            applied: Arc::clone(&self.applied),
            shown: Arc::clone(&self.shown),
        };
        let backups = self.folder.path().join("backups");
        let files = Box::new(WindowsFiles);
        Settings::new(Box::new(program), files, backups, self.preferences())
    }

    /// The preferences of a new start.
    fn preferences(&self) -> Arc<PreferenceStore> {
        let folder = self.folder.path().join("data");
        Arc::new(PreferenceStore::open(Box::new(WindowsFiles), folder))
    }

    /// The settings that the program got to use at once, before and after each save.
    fn applied(&self) -> Vec<(Value, Value)> {
        self.applied.lock().unwrap().clone()
    }

    /// What is in the file now.
    fn text(&self) -> String {
        fs::read_to_string(&self.path).unwrap()
    }

    /// Lets somebody else write to the file.
    fn overwrite(&self, text: &str) {
        fs::write(&self.path, text).unwrap();
    }

    /// The names of the files next to the settings file.
    fn neighbours(&self) -> Vec<String> {
        fs::read_dir(self.folder.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| name != "komorebi.json" && name != "backups" && name != "data")
            .collect()
    }
}

/// Gives a setting at the top of the file a value.
fn set(settings: &Settings, name: &str, value: Value) -> SettingsFile {
    let path = vec![PathStep::Name(name.to_owned())];
    settings.edit(SettingsEdit::Set { path, value }).unwrap()
}

/// A file that Windows would run instead of showing its text.
mod given_a_file_that_is_no_settings_file {
    use super::*;

    #[test]
    fn when_it_is_opened_then_it_is_refused_and_the_other_one_stays_open() {
        let place = Place::with("{}");
        let settings = place.open();
        let program = place.folder.path().join("tool.bat");
        fs::write(&program, "{}").unwrap();

        assert_eq!(settings.open(&program), Err(NO_SETTINGS_FILE.to_owned()));

        assert_eq!(settings.path(), Ok(place.path.clone()));
    }
}

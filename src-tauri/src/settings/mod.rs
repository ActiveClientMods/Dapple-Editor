//! The settings file that is open in the window.

pub mod commands;
mod opened_file;
mod settings_edit;
mod settings_file;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use document::Draft;
use komorebi::SettingsProgram;
use saving::{FileSystem, Reason};
use schema::Setting;
use tracing::{info, warn};

use self::opened_file::OpenedFile;
use self::settings_edit::SettingsEdit;
use self::settings_file::{Content, SettingsFile};

/// The sentence for a step that needs an open file.
const NOTHING_OPEN: &str = "No settings file is open. Choose one first.";

/// Finds and reads the settings file, and keeps the one that is open with its changes.
pub struct Settings {
    /// The program that uses the settings.
    program: Box<dyn SettingsProgram>,
    /// Reads the file.
    files: Box<dyn FileSystem>,
    /// The file that is open.
    opened: Mutex<Option<OpenedFile>>,
}

impl Settings {
    /// Starts without an open file.
    pub fn new(program: Box<dyn SettingsProgram>, files: Box<dyn FileSystem>) -> Self {
        Self {
            program,
            files,
            opened: Mutex::new(None),
        }
    }

    /// Opens the file that the program uses. There is nothing to open if it doesn't exist yet.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be found or read.
    fn find(&self) -> Result<Option<SettingsFile>, String> {
        let found = self.program.find().map_err(|error| {
            warn!("The settings file was not found");
            error.to_string()
        })?;
        found.map(|path| self.open(&path)).transpose()
    }

    /// Opens a file. If that fails, the one from before stays open.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be read.
    fn open(&self, path: &Path) -> Result<SettingsFile, String> {
        let content = self.files.read(path).map_err(|error| {
            warn!(kind = %error.kind(), "The settings file can't be read");
            format!(
                "\"{}\" can't be read. {}",
                path.display(),
                Reason::from(error)
            )
        })?;
        let opened = OpenedFile::new(path, &content);
        let view = opened.view();
        info!(
            bytes = content.len(),
            is_editable = matches!(view.content, Content::Editable { .. }),
            "Opened the settings file"
        );
        *self.lock() = Some(opened);
        Ok(view)
    }

    /// The path of the open file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open.
    fn path(&self) -> Result<PathBuf, String> {
        let opened = self.lock();
        let opened = opened.as_ref().ok_or(NOTHING_OPEN)?;
        Ok(opened.path().to_owned())
    }

    /// Describes all settings that the program knows.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the program can't tell.
    fn describe(&self) -> Result<Vec<Setting>, String> {
        self.program.describe().map_err(|error| {
            warn!("The settings can't be described");
            error.to_string()
        })
    }

    /// Changes one setting. The file on the disk stays as it is.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the change can't be made. Nothing is changed then.
    fn edit(&self, edit: SettingsEdit) -> Result<SettingsFile, String> {
        self.change(|draft| {
            draft.apply(edit.into()).map_err(|error| {
                warn!("A change was not made");
                error.to_string()
            })
        })
    }

    /// Takes the last change back.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file can be edited.
    fn undo(&self) -> Result<SettingsFile, String> {
        self.change(|draft| {
            draft.undo();
            Ok(())
        })
    }

    /// Brings the last undone change back.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file can be edited.
    fn redo(&self) -> Result<SettingsFile, String> {
        self.change(|draft| {
            draft.redo();
            Ok(())
        })
    }

    /// Changes the draft of the open file and shows the result.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when there is nothing to edit, or when `change` fails.
    fn change(
        &self,
        change: impl FnOnce(&mut Draft) -> Result<(), String>,
    ) -> Result<SettingsFile, String> {
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        let draft = opened
            .draft()
            .ok_or("The settings file has a mistake. Correct it first.")?;
        change(draft)?;
        Ok(opened.view())
    }

    /// The open file. Nobody else can use it until the result is dropped.
    fn lock(&self) -> MutexGuard<'_, Option<OpenedFile>> {
        self.opened.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    //! Tests which file is open, with invented files.

    use std::fs;
    use std::sync::Arc;

    use komorebi::{
        CommandRunner, DescribeError, FindError, Finished, Komorebi, Komorebic, RunError,
    };
    use saving::WindowsFiles;
    use tempfile::tempdir;

    use super::*;

    /// Always finds the same.
    struct Finds(Option<PathBuf>);

    impl SettingsProgram for Finds {
        fn find(&self) -> Result<Option<PathBuf>, FindError> {
            Ok(self.0.clone())
        }

        fn describe(&self) -> Result<Vec<Setting>, DescribeError> {
            Ok(Vec::new())
        }
    }

    /// Finds no program to run.
    struct NoPrograms;

    impl CommandRunner for NoPrograms {
        fn run(
            &self,
            _: &std::ffi::OsStr,
            _: &[&str],
            _: std::time::Duration,
        ) -> Result<Finished, RunError> {
            Err(RunError::NotFound)
        }
    }

    /// The settings of a program that finds `path`, read from the real disk.
    fn settings(path: Option<PathBuf>) -> Settings {
        Settings::new(Box::new(Finds(path)), Box::new(WindowsFiles))
    }

    /// komorebi knows its file.
    mod given_a_file {
        use super::*;

        #[test]
        fn when_it_is_found_then_it_is_open_and_unchanged() {
            let folder = tempdir().unwrap();
            let path = folder.path().join("komorebi.json");
            fs::write(&path, "{\r\n\t\"border\": true\r\n}").unwrap();
            let settings = settings(Some(path.clone()));

            let file = settings.find().unwrap().unwrap();

            assert_eq!(file.text, "{\r\n\t\"border\": true\r\n}");
            assert!(matches!(file.content, Content::Editable { .. }));
            assert_eq!(settings.path(), Ok(path.clone()));
            assert_eq!(fs::read(&path).unwrap(), b"{\r\n\t\"border\": true\r\n}");
        }

        #[test]
        fn when_another_one_cannot_be_read_then_it_stays_open() {
            let folder = tempdir().unwrap();
            let path = folder.path().join("komorebi.json");
            fs::write(&path, "{}").unwrap();
            let settings = settings(Some(path.clone()));
            settings.find().unwrap();

            let sentence = settings.open(&folder.path().join("gone.json")).unwrap_err();

            assert!(
                sentence.contains("gone.json\" can't be read."),
                "{sentence}"
            );
            assert_eq!(settings.path(), Ok(path));
        }
    }

    /// A file with settings, and changes to them.
    mod given_an_open_file {
        use serde_json::json;

        use super::*;
        use crate::settings::settings_edit::PathStep;

        /// Changes the width of the border.
        fn set_width(settings: &Settings, width: u32) -> SettingsFile {
            let edit = SettingsEdit::Set {
                path: vec![PathStep::Name("border_width".to_owned())],
                value: json!(width),
            };
            settings.edit(edit).unwrap()
        }

        #[test]
        fn when_a_setting_changes_then_only_the_window_knows_about_it() {
            let folder = tempdir().unwrap();
            let path = folder.path().join("komorebi.json");
            fs::write(&path, "{ \"border_width\": 4 } // mine").unwrap();
            let settings = settings(Some(path.clone()));
            settings.find().unwrap();

            let file = set_width(&settings, 6);

            assert_eq!(file.text, "{ \"border_width\": 6 } // mine");
            assert_eq!(
                file.content,
                Content::Editable {
                    current: json!({ "border_width": 6 }),
                    saved: json!({ "border_width": 4 }),
                    can_undo: true,
                    can_redo: false,
                }
            );
            assert_eq!(fs::read(&path).unwrap(), b"{ \"border_width\": 4 } // mine");
        }

        #[test]
        fn when_a_change_is_undone_then_it_can_be_brought_back() {
            let folder = tempdir().unwrap();
            let path = folder.path().join("komorebi.json");
            fs::write(&path, "{}").unwrap();
            let settings = settings(Some(path));
            settings.find().unwrap();
            let changed = set_width(&settings, 6);

            assert_eq!(settings.undo().unwrap().text, "{}");
            assert_eq!(settings.redo().unwrap(), changed);
        }

        #[test]
        fn when_it_has_a_mistake_then_nothing_can_be_changed() {
            let folder = tempdir().unwrap();
            let path = folder.path().join("komorebi.json");
            fs::write(&path, "{").unwrap();
            let settings = settings(Some(path));
            settings.find().unwrap();

            let sentence = settings.edit(SettingsEdit::Remove { path: vec![] });

            assert!(sentence.unwrap_err().contains("Correct it first"));
        }
    }

    /// komorebi has no file yet, or can't tell.
    mod given_no_file {
        use super::*;

        #[test]
        fn when_it_is_looked_for_then_nothing_is_open() {
            let settings = settings(None);
            assert!(settings.find().unwrap().is_none());
            assert!(settings.path().unwrap_err().contains("Choose one"));
        }

        #[test]
        fn when_komorebi_is_missing_then_the_user_hears_about_it() {
            let komorebic = Komorebic::new("komorebic", Arc::new(NoPrograms));
            let program = Komorebi::new(komorebic, None);
            let settings = Settings::new(Box::new(program), Box::new(WindowsFiles));
            assert!(settings.find().unwrap_err().contains("Install komorebi"));
        }
    }
}

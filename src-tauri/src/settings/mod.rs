//! The settings file that is open in the window.

pub mod commands;
mod settings_file;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use komorebi::SettingsProgram;
use saving::{FileSystem, Reason};
use tracing::{info, warn};

use self::settings_file::SettingsFile;

/// Finds and reads the settings file, and remembers which one is open.
pub struct Settings {
    /// The program that uses the settings.
    program: Box<dyn SettingsProgram>,
    /// Reads the file.
    files: Box<dyn FileSystem>,
    /// The file that is open.
    opened: Mutex<Option<PathBuf>>,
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
        let file = SettingsFile::new(path, &content);
        info!(
            bytes = content.len(),
            line_of_mistake = file.line_of_mistake(),
            "Opened the settings file"
        );
        *self.opened.lock().unwrap_or_else(PoisonError::into_inner) = Some(path.to_owned());
        Ok(file)
    }

    /// The path of the open file.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open.
    fn opened(&self) -> Result<PathBuf, String> {
        let opened = self.opened.lock().unwrap_or_else(PoisonError::into_inner);
        opened
            .clone()
            .ok_or_else(|| "No settings file is open. Choose one first.".to_owned())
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
    use schema::Setting;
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

            assert_eq!(file.text(), "{\r\n\t\"border\": true\r\n}");
            assert_eq!(file.line_of_mistake(), None);
            assert_eq!(settings.opened(), Ok(path.clone()));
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
            assert_eq!(settings.opened(), Ok(path));
        }
    }

    /// komorebi has no file yet, or can't tell.
    mod given_no_file {
        use super::*;

        #[test]
        fn when_it_is_looked_for_then_nothing_is_open() {
            let settings = settings(None);
            assert!(settings.find().unwrap().is_none());
            assert!(settings.opened().unwrap_err().contains("Choose one"));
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

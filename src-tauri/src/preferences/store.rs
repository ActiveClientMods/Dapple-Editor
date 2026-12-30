//! Keeps the preferences in a small file of Dapple.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use saving::{FileSystem, write_whole};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use super::{Preferences, StartFile};
use crate::files::is_same_file;

/// The name of the file.
const NAME: &str = "preferences.json";

/// What is in the file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Stored {
    /// What the user chose.
    #[serde(flatten)]
    preferences: Preferences,
    /// The settings file that was open last. The window never gets it.
    last_file: Option<PathBuf>,
    /// The script with hotkeys that the user chose, if they don't want the one that Dapple finds. The window
    /// never gets it.
    script: Option<PathBuf>,
    /// The profile that was used last.
    profile: Option<UsedProfile>,
}

/// A profile that a settings file got its content from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UsedProfile {
    /// The name of the profile.
    name: String,
    /// The settings file.
    file: PathBuf,
}

/// The preferences and the file with them.
pub struct PreferenceStore {
    /// Reads and writes the file.
    files: Box<dyn FileSystem>,
    /// The folder of the file. It doesn't have to exist yet.
    folder: PathBuf,
    /// What counts now.
    stored: Mutex<Stored>,
    /// Why the file couldn't be read or written, as a sentence for the user.
    problem: Mutex<Option<String>>,
}

impl PreferenceStore {
    /// Reads the file in `folder`. Without one, or when it can't be read, the usual preferences count.
    pub fn open(files: Box<dyn FileSystem>, folder: PathBuf) -> Self {
        let read = match files.read(&folder.join(NAME)) {
            Ok(content) => serde_json::from_slice(&content).map_err(io::Error::from),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Stored::default()),
            Err(error) => Err(error),
        };
        let (mut stored, problem) = match read {
            Ok(stored) => (stored, None),
            Err(error) => {
                warn!(kind = %error.kind(), "The preferences can't be read");
                let problem = "Your preferences can't be read, so the usual ones count. \
                    Choose them again to replace the file.";
                (Stored::default(), Some(problem.to_owned()))
            }
        };
        stored.preferences = stored.preferences.within_limits();
        Self {
            files,
            folder,
            stored: Mutex::new(stored),
            problem: Mutex::new(problem),
        }
    }

    /// What counts now.
    pub fn preferences(&self) -> Preferences {
        self.lock().preferences
    }

    /// Why the file couldn't be read or written, as a sentence for the user. It is gone as soon as it can.
    pub fn problem(&self) -> Option<String> {
        self.lock_problem().clone()
    }

    /// The file to open at the start, if it isn't the one that komorebi uses.
    pub fn start_file(&self) -> Option<PathBuf> {
        let stored = self.lock();
        match stored.preferences.start_file {
            StartFile::Komorebi => None,
            StartFile::Last => stored.last_file.clone(),
        }
    }

    /// Keeps other preferences, and returns those that count now.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be written. The old ones count then.
    pub fn change(&self, preferences: Preferences) -> Result<Preferences, String> {
        let mut stored = self.lock();
        let preferences = preferences.within_limits();
        let changed = Stored {
            preferences,
            ..stored.clone()
        };
        self.replace(&mut stored, changed)?;
        info!("Changed the preferences");
        Ok(preferences)
    }

    /// Remembers which settings file is open. The user can go on when that fails, so the reason is only a
    /// [`Self::problem`].
    pub fn remember_file(&self, path: &Path) {
        let mut stored = self.lock();
        if stored.last_file.as_deref() == Some(path) {
            return;
        }
        let changed = Stored {
            last_file: Some(path.to_owned()),
            ..stored.clone()
        };
        if let Err(reason) = self.replace(&mut stored, changed) {
            *self.lock_problem() = Some(reason);
        }
    }

    /// The script with hotkeys that the user chose.
    pub fn script(&self) -> Option<PathBuf> {
        self.lock().script.clone()
    }

    /// Remembers the script that the user chose. The user can go on when that fails, so the reason is only a
    /// [`Self::problem`].
    pub fn remember_script(&self, path: &Path) {
        let mut stored = self.lock();
        let changed = Stored {
            script: Some(path.to_owned()),
            ..stored.clone()
        };
        if let Err(reason) = self.replace(&mut stored, changed) {
            *self.lock_problem() = Some(reason);
        }
    }

    /// The name of the profile that this settings file got its content from. Both can have changed since.
    pub fn profile_of(&self, file: &Path) -> Option<String> {
        let stored = self.lock();
        let used = stored.profile.as_ref()?;
        is_same_file(&used.file, file).then(|| used.name.clone())
    }

    /// Remembers which profile a settings file got its content from, or that it has none any more. The user can
    /// go on when that fails, so the reason is only a [`Self::problem`].
    pub fn remember_profile(&self, file: &Path, name: Option<&str>) {
        let mut stored = self.lock();
        let profile = name.map(|name| UsedProfile {
            name: name.to_owned(),
            file: file.to_owned(),
        });
        if stored.profile == profile {
            return;
        }
        let changed = Stored {
            profile,
            ..stored.clone()
        };
        if let Err(reason) = self.replace(&mut stored, changed) {
            *self.lock_problem() = Some(reason);
        }
    }

    /// Writes the file, and only then lets the new content count.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file can't be written.
    fn replace(&self, stored: &mut Stored, changed: Stored) -> Result<(), String> {
        self.write(&changed).map_err(|error| {
            warn!(kind = %error.kind(), "The preferences can't be written");
            let folder = self.folder.display();
            format!(
                "Your preferences can't be saved. Check whether you may write to \"{folder}\" and try again."
            )
        })?;
        *stored = changed;
        *self.lock_problem() = None;
        Ok(())
    }

    /// Writes the content.
    fn write(&self, content: &Stored) -> io::Result<()> {
        let content = serde_json::to_vec_pretty(content)?;
        write_whole(&*self.files, &self.folder.join(NAME), &content)
    }

    /// The content. Nobody else can use it until the result is dropped.
    fn lock(&self) -> MutexGuard<'_, Stored> {
        self.stored.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The problem. Nobody else can use it until the result is dropped.
    fn lock_problem(&self) -> MutexGuard<'_, Option<String>> {
        self.problem.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    //! Tests with files on the real disk.

    use std::fs;

    use saving::WindowsFiles;
    use tempfile::{TempDir, tempdir};

    use super::*;
    use crate::preferences::{Appearance, ColourTheme};

    /// Opens the preferences in a folder, as after a start.
    fn open(folder: &TempDir) -> PreferenceStore {
        PreferenceStore::open(Box::new(WindowsFiles), folder.path().join("data"))
    }

    /// Writes the file by hand.
    fn put(folder: &TempDir, content: &str) {
        fs::create_dir_all(folder.path().join("data")).unwrap();
        fs::write(folder.path().join("data").join(NAME), content).unwrap();
    }

    /// Preferences that differ from the usual ones.
    fn others() -> Preferences {
        Preferences {
            appearance: Appearance::Dark,
            theme: ColourTheme::Nord,
            shows_changes: false,
            shows_names: false,
            start_file: StartFile::Last,
            kept_backups: 3,
        }
    }

    /// The first start.
    mod given_no_file {
        use super::*;

        #[test]
        fn when_it_is_opened_then_the_usual_ones_count_and_nothing_is_written() {
            let folder = tempdir().unwrap();
            let store = open(&folder);
            assert_eq!(store.preferences(), Preferences::default());
            assert_eq!(store.problem(), None);
            assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
        }

        #[test]
        fn when_they_are_changed_then_they_count_after_the_next_start() {
            let folder = tempdir().unwrap();
            let store = open(&folder);
            assert_eq!(store.change(others()), Ok(others()));
            assert_eq!(store.preferences(), others());
            assert_eq!(open(&folder).preferences(), others());
        }

        #[test]
        fn when_the_number_of_backups_is_too_small_or_large_then_the_nearest_one_counts() {
            let store = open(&tempdir().unwrap());
            for (chosen, expected) in [(0, 1), (1000, 100)] {
                let chosen = Preferences {
                    kept_backups: chosen,
                    ..others()
                };
                assert_eq!(store.change(chosen).unwrap().kept_backups, expected);
            }
        }
    }

    /// A settings file that was open.
    mod given_a_remembered_file {
        use super::*;

        #[test]
        fn when_the_last_one_should_open_then_it_is_known_after_the_next_start() {
            let folder = tempdir().unwrap();
            let store = open(&folder);
            let file = Path::new(r"C:\a\komorebi.json");
            store.remember_file(file);
            assert_eq!(store.start_file(), None);

            store.change(others()).unwrap();

            assert_eq!(open(&folder).start_file().as_deref(), Some(file));
        }
    }

    /// A settings file that got its content from a profile.
    mod given_a_used_profile {
        use super::*;

        #[test]
        fn when_the_app_starts_again_then_it_is_known_only_for_this_file() {
            let folder = tempdir().unwrap();
            let file = Path::new(r"C:\a\komorebi.json");
            open(&folder).remember_profile(file, Some("Work"));
            let store = open(&folder);
            assert_eq!(store.profile_of(file).as_deref(), Some("Work"));
            assert_eq!(store.profile_of(Path::new(r"C:\b\komorebi.json")), None);

            store.remember_profile(file, None);

            assert_eq!(open(&folder).profile_of(file), None);
        }
    }

    /// Files that somebody changed by hand, or a crash left behind.
    mod given_a_file_that_is_not_as_usual {
        use super::*;

        #[test]
        fn when_a_part_is_missing_then_only_that_part_is_as_usual() {
            let folder = tempdir().unwrap();
            put(&folder, r#"{ "appearance": "dark", "keptBackups": 0 }"#);
            let store = open(&folder);
            let expected = Preferences {
                appearance: Appearance::Dark,
                kept_backups: 1,
                ..Preferences::default()
            };
            assert_eq!(store.preferences(), expected);
            assert_eq!(store.problem(), None);
        }

        #[test]
        fn when_it_has_a_mistake_then_the_user_hears_of_it_and_it_can_be_replaced() {
            let folder = tempdir().unwrap();
            put(&folder, "{ nothing");
            let store = open(&folder);
            assert_eq!(store.preferences(), Preferences::default());
            assert!(store.problem().is_some());

            store.change(others()).unwrap();

            assert_eq!(store.problem(), None);

            assert_eq!(open(&folder).problem(), None);
        }

        #[test]
        fn when_a_crash_left_half_of_one_then_it_can_be_changed() {
            let folder = tempdir().unwrap();
            put(&folder, "{}");
            let unfinished = folder.path().join("data").join("preferences.json.tmp");
            fs::write(unfinished, "{ \"app").unwrap();
            let store = open(&folder);
            store.change(others()).unwrap();
            assert_eq!(open(&folder).preferences(), others());
        }

        #[test]
        fn when_it_cannot_be_written_then_the_old_ones_count_and_the_reason_is_told() {
            let folder = tempdir().unwrap();
            // A file is where the folder should be
            fs::write(folder.path().join("data"), "").unwrap();
            let store = open(&folder);
            let message = store.change(others()).unwrap_err();
            assert!(message.starts_with("Your preferences can't be saved."));
            assert_eq!(store.preferences(), Preferences::default());

            store.remember_file(Path::new("komorebi.json"));
            assert_eq!(store.problem(), Some(message));
        }
    }
}

//! Settings files that are kept under a name, to switch between them.
//!
//! Each one is a usual settings file in a folder of Dapple. So people can copy one, give it away, or put one there.

pub mod commands;
mod name;

use std::path::{Path, PathBuf};

use saving::{FileSystem, Reason, write_whole};
use tracing::warn;

/// The profiles of all settings files.
pub struct Profiles {
    /// Reads and writes them.
    files: Box<dyn FileSystem>,
    /// Where they are. The folder doesn't have to exist yet.
    folder: PathBuf,
}

/// One of the profiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Its name. No other profile has the same.
    pub name: String,
    /// Its file.
    path: PathBuf,
}

impl Profiles {
    /// Looks for profiles in this folder.
    pub fn new(files: Box<dyn FileSystem>, folder: PathBuf) -> Self {
        Self { files, folder }
    }

    /// Lists them in the order of their names.
    ///
    /// # Errors
    ///
    /// Fails when the folder can't be read.
    pub fn list(&self) -> Result<Vec<Profile>, ProfileError> {
        let files = self
            .files
            .file_names(&self.folder)
            .map_err(|error| ProfileError::List(error.into()))?;
        let mut profiles: Vec<_> = files
            .iter()
            .filter_map(|file| {
                Some(Profile {
                    name: name::from_file(file)?,
                    path: self.folder.join(file),
                })
            })
            .collect();
        profiles.sort_by_cached_key(|profile| (profile.name.to_lowercase(), profile.path.clone()));
        // Two files that somebody put there can stand for the same name
        profiles.dedup_by(|one, other| name::is_same(&one.name, &other.name));
        Ok(profiles)
    }

    /// Finds the profile with this name.
    ///
    /// # Errors
    ///
    /// Fails when there is none, or the folder can't be read.
    pub fn find(&self, name: &str) -> Result<Profile, ProfileError> {
        let mut profiles = self.list()?.into_iter();
        profiles
            .find(|one| name::is_same(&one.name, name))
            .ok_or(ProfileError::Gone)
    }

    /// The content of a profile.
    ///
    /// # Errors
    ///
    /// Fails when it can't be read.
    pub fn read(&self, profile: &Profile) -> Result<Vec<u8>, ProfileError> {
        self.files
            .read(&profile.path)
            .map_err(|error| ProfileError::Read(error.into()))
    }

    /// Keeps a content under a new name.
    ///
    /// # Errors
    ///
    /// Fails when the name isn't allowed or belongs to another profile, or when Windows refuses to write.
    pub fn add(&self, name: &str, content: &[u8]) -> Result<Profile, ProfileError> {
        let name = name::check(name).map_err(ProfileError::Name)?;
        self.expect_free(name)?;
        let profile = Profile {
            name: name.to_owned(),
            path: self.folder.join(name::to_file(name)),
        };
        self.replace(&profile, content)?;
        Ok(profile)
    }

    /// Gives a profile another content. The old one is lost.
    ///
    /// # Errors
    ///
    /// Fails when Windows refuses to write. The old content is still there then.
    pub fn replace(&self, profile: &Profile, content: &[u8]) -> Result<(), ProfileError> {
        write_whole(&*self.files, &profile.path, content)
            .map_err(|error| ProfileError::Write(error.into()))
    }

    /// Gives a profile another name.
    ///
    /// # Errors
    ///
    /// Fails when the name isn't allowed or belongs to another profile, or when Windows refuses it.
    pub fn rename(&self, profile: &Profile, name: &str) -> Result<Profile, ProfileError> {
        let name = name::check(name).map_err(ProfileError::Name)?;
        if !name::is_same(name, &profile.name) {
            self.expect_free(name)?;
        }
        let path = self.folder.join(name::to_file(name));
        self.files
            .rename(&profile.path, &path)
            .map_err(|error| ProfileError::Write(error.into()))?;
        Ok(Profile {
            name: name.to_owned(),
            path,
        })
    }

    /// Deletes a profile for good.
    ///
    /// # Errors
    ///
    /// Fails when Windows refuses it.
    pub fn delete(&self, profile: &Profile) -> Result<(), ProfileError> {
        self.files
            .remove(&profile.path)
            .map_err(|error| ProfileError::Delete(error.into()))
    }

    /// The folder with the files. It exists afterwards, so that it can be shown.
    ///
    /// # Errors
    ///
    /// Fails when it can't be created.
    pub fn folder(&self) -> Result<&Path, ProfileError> {
        self.files
            .create_folder(&self.folder)
            .map_err(|error| ProfileError::Write(error.into()))?;
        Ok(&self.folder)
    }

    /// Fails when a profile already has this name.
    fn expect_free(&self, name: &str) -> Result<(), ProfileError> {
        match self.find(name) {
            Ok(_) => Err(ProfileError::Taken),
            Err(ProfileError::Gone) => Ok(()),
            Err(error) => Err(error),
        }
    }
}

/// What can go wrong with profiles. Each one is a sentence for the user.
#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    /// The name isn't allowed.
    #[error("{0}")]
    Name(&'static str),
    /// Another profile has the name.
    #[error("There is already a profile with this name. Choose another one.")]
    Taken,
    /// There is no profile with this name.
    #[error("This profile isn't there any more. Choose another one.")]
    Gone,
    /// The folder can't be read.
    #[error("The list of profiles can't be read. {0}")]
    List(Reason),
    /// The file can't be read.
    #[error("The profile can't be read. {0}")]
    Read(Reason),
    /// The file can't be written or renamed.
    #[error("The profile can't be saved. {0}")]
    Write(Reason),
    /// The file can't be deleted.
    #[error("The profile can't be deleted. {0}")]
    Delete(Reason),
}

impl From<ProfileError> for String {
    /// What the user reads. The log only says that something was wrong, as names of profiles are private.
    fn from(error: ProfileError) -> Self {
        warn!("Something is wrong with a profile");
        error.to_string()
    }
}

#[cfg(test)]
mod tests {
    //! Tests with files on the real disk.

    use std::fs;
    use std::os::windows::fs::OpenOptionsExt;

    use saving::WindowsFiles;
    use tempfile::{TempDir, tempdir};

    use super::*;

    /// The profiles in a folder that doesn't exist yet.
    fn profiles(folder: &TempDir) -> Profiles {
        Profiles::new(Box::new(WindowsFiles), folder.path().join("profiles"))
    }

    /// The names in their order.
    fn names(profiles: &Profiles) -> Vec<String> {
        let list = profiles.list().unwrap();
        list.into_iter().map(|one| one.name).collect()
    }

    /// No profile at all.
    mod given_no_profiles {
        use super::*;

        #[test]
        fn when_they_are_listed_then_there_is_none_and_nothing_is_written() {
            let folder = tempdir().unwrap();
            assert_eq!(names(&profiles(&folder)), Vec::<String>::new());
            assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
        }

        #[test]
        fn when_some_are_added_then_they_keep_their_bytes_and_are_in_order() {
            let folder = tempdir().unwrap();
            let profiles = profiles(&folder);
            let content = b"\xef\xbb\xbf{ // mine\r\n}";
            for name in ["work", " Games ", "a/b"] {
                profiles.add(name, content).unwrap();
            }
            assert_eq!(names(&profiles), ["a/b", "Games", "work"]);
            let work = profiles.find("WORK").unwrap();
            assert_eq!(profiles.read(&work).unwrap(), content);
            assert_eq!(fs::read_dir(profiles.folder().unwrap()).unwrap().count(), 3);
        }
    }

    /// Two profiles.
    mod given_two_profiles {
        use super::*;

        /// Adds them.
        fn two(folder: &TempDir) -> Profiles {
            let profiles = profiles(folder);
            profiles.add("Work", b"1").unwrap();
            profiles.add("Games", b"2").unwrap();
            profiles
        }

        #[test]
        fn when_a_name_is_taken_then_nothing_is_overwritten() {
            let folder = tempdir().unwrap();
            let profiles = two(&folder);
            let games = profiles.find("Games").unwrap();
            assert!(matches!(
                profiles.add("WORK", b"3"),
                Err(ProfileError::Taken)
            ));
            assert!(matches!(
                profiles.rename(&games, "work"),
                Err(ProfileError::Taken)
            ));
            let work = profiles.find("Work").unwrap();
            assert_eq!(profiles.read(&work).unwrap(), b"1");
            assert_eq!(names(&profiles), ["Games", "Work"]);
        }

        #[test]
        fn when_one_is_renamed_then_it_keeps_its_content() {
            let folder = tempdir().unwrap();
            let profiles = two(&folder);
            let work = profiles.find("Work").unwrap();
            let louder = profiles.rename(&work, "WORK").unwrap();
            assert_eq!(names(&profiles), ["Games", "WORK"]);
            let office = profiles.rename(&louder, "Office?").unwrap();
            assert_eq!(names(&profiles), ["Games", "Office?"]);
            assert_eq!(profiles.read(&office).unwrap(), b"1");
        }

        #[test]
        fn when_one_gets_another_content_or_is_deleted_then_the_other_one_stays() {
            let folder = tempdir().unwrap();
            let profiles = two(&folder);
            let work = profiles.find("Work").unwrap();
            profiles.replace(&work, b"3").unwrap();
            assert_eq!(profiles.read(&work).unwrap(), b"3");

            profiles.delete(&work).unwrap();

            assert_eq!(names(&profiles), ["Games"]);
            assert!(matches!(profiles.find("Work"), Err(ProfileError::Gone)));
            assert!(profiles.read(&work).is_err());
        }

        #[test]
        fn when_one_is_locked_then_its_old_content_stays_and_the_reason_is_told() {
            let folder = tempdir().unwrap();
            let profiles = two(&folder);
            let work = profiles.find("Work").unwrap();
            // Another program reads it, and lets others do the same
            let reader = fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(&work.path)
                .unwrap();
            let sentence = String::from(profiles.replace(&work, b"3").unwrap_err());
            assert!(
                sentence.starts_with("The profile can't be saved."),
                "{sentence}"
            );
            assert_eq!(profiles.read(&work).unwrap(), b"1");
            assert_eq!(fs::read_dir(&profiles.folder).unwrap().count(), 2);
            drop(reader);
        }
    }

    /// Files that somebody put into the folder.
    mod given_files_of_the_user {
        use super::*;

        #[test]
        fn when_they_are_listed_then_settings_files_are_profiles_and_no_name_comes_twice() {
            let folder = tempdir().unwrap();
            let profiles = profiles(&folder);
            let place = profiles.folder().unwrap();
            for file in ["100%.json", "100%25.json", "notes.txt", "half.json.tmp"] {
                fs::write(place.join(file), "{}").unwrap();
            }
            assert_eq!(names(&profiles), ["100%"]);
        }
    }
}

//! Uses profiles for the open settings file.

use std::path::PathBuf;

use document::Document;
use serde::Serialize;
use tracing::{info, warn};
use ts_rs::TS;

use super::review::mark_new;
use super::settings_file::SettingsFile;
use super::{HAS_MISTAKE, NOTHING_OPEN, Settings};
use crate::files::SaveOutcome;
use crate::files::comparison::ComparedLine;
use crate::profiles::{Profile, ProfileError, Profiles};

/// A profile, as the window shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProfileView {
    /// Its name. No other profile has the same.
    pub name: String,
    /// What it has to do with the open file.
    pub usage: ProfileUsage,
}

/// What a profile has to do with the open settings file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProfileUsage {
    /// Nothing.
    Other,
    /// The file has exactly this content.
    InUse,
    /// The file got its content from this profile, and one of the two has changed since.
    Changed,
}

impl Settings {
    /// Lists the profiles, and tells which one the open file uses.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open or the list can't be read.
    pub fn list_profiles(&self, profiles: &Profiles) -> Result<Vec<ProfileView>, String> {
        let (path, content) = self.on_disk()?;
        let list = profiles.list()?;
        let last = self.preferences.profile_of(&path);
        let last = last.and_then(|name| profiles.find(&name).ok());
        let is_equal = |profile: &Profile| match profiles.read(profile) {
            Ok(kept) => kept == content,
            Err(error) => {
                // The user hears about it when they open or use this one. The others are fine
                warn!(
                    is_gone = matches!(error, ProfileError::Gone),
                    "A profile can't be compared"
                );
                false
            }
        };
        // Two profiles can have the same content. Then it is the one that was used last
        let used = last
            .iter()
            .chain(&list)
            .find(|profile| is_equal(profile))
            .cloned();
        let usage_of = |profile: &Profile| {
            if used.as_ref() == Some(profile) {
                ProfileUsage::InUse
            } else if used.is_none() && last.as_ref() == Some(profile) {
                ProfileUsage::Changed
            } else {
                ProfileUsage::Other
            }
        };
        Ok(list
            .iter()
            .map(|profile| ProfileView {
                name: profile.name.clone(),
                usage: usage_of(profile),
            })
            .collect())
    }

    /// Shows which lines of the file on the disk change when a profile is used.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when one of the two can't be read.
    pub fn compare_with_profile(
        &self,
        profiles: &Profiles,
        name: &str,
    ) -> Result<Vec<Vec<ComparedLine>>, String> {
        let kept = profiles.read(&profiles.find(name)?)?;
        self.compare_with(&kept)
    }

    /// Keeps the open file under a new name, as it is on the disk.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file has a mistake, or when the name or Windows doesn't allow
    /// it.
    pub fn save_as_profile(&self, profiles: &Profiles, name: &str) -> Result<(), String> {
        let (path, content) = self.on_disk_without_mistake()?;
        let profile = profiles.add(name, &content)?;
        info!("Added a profile");
        self.preferences
            .remember_profile(&path, Some(&profile.name));
        Ok(())
    }

    /// Replaces the content of a profile by the open file, as it is on the disk.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file has a mistake, or when the profile can't be written.
    pub fn update_profile(&self, profiles: &Profiles, name: &str) -> Result<(), String> {
        let (path, content) = self.on_disk_without_mistake()?;
        let profile = profiles.find(name)?;
        profiles.replace(&profile, &content)?;
        info!("Updated a profile");
        self.preferences
            .remember_profile(&path, Some(&profile.name));
        Ok(())
    }

    /// Gives a profile another name.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the name or Windows doesn't allow it.
    pub fn rename_profile(
        &self,
        profiles: &Profiles,
        name: &str,
        new_name: &str,
    ) -> Result<(), String> {
        let path = self.path()?;
        let profile = profiles.find(name)?;
        let was_used = self.preferences.profile_of(&path).as_deref() == Some(&profile.name);
        let renamed = profiles.rename(&profile, new_name)?;
        info!("Renamed a profile");
        if was_used {
            self.preferences
                .remember_profile(&path, Some(&renamed.name));
        }
        Ok(())
    }

    /// Deletes a profile for good. The open file stays as it is.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when Windows refuses it.
    pub fn delete_profile(&self, profiles: &Profiles, name: &str) -> Result<(), String> {
        profiles.delete(&profiles.find(name)?)?;
        info!("Deleted a profile");
        Ok(())
    }

    /// Replaces the file by a profile. The version from now becomes a backup, so this can be undone. Changes that
    /// are not saved are gone.
    ///
    /// A profile can come from somebody else or from an older komorebi, so it is checked like any other change.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user that says what is wrong with the profile, or what happened to the file.
    pub fn use_profile(
        &self,
        profiles: &Profiles,
        name: &str,
    ) -> Result<SaveOutcome<SettingsFile>, String> {
        let profile = profiles.find(name)?;
        let name = &profile.name;
        let content = profiles.read(&profile)?;
        let mut opened = self.lock();
        let opened = opened.as_mut().ok_or(NOTHING_OPEN)?;
        let path = opened.path().to_owned();

        let refuse = |reason: &str| format!("\"{name}\" can't be used. {reason}");
        let document =
            Document::from_bytes(&content).map_err(|error| refuse(&error.to_string()))?;
        if !document.value().is_object() {
            return Err(refuse("It holds no settings."));
        }
        let find = |settings| {
            let found = self.program.find_problems(&settings);
            found.map_err(|error| error.to_string())
        };
        // What komorebi puts up with in the file now is no reason against the profile
        let known = opened.settings_on_disk().map(find).transpose()?;
        let problems = mark_new(find(document.value())?, &known.unwrap_or_default());
        if let Some(problem) = problems.iter().find(|one| one.is_new) {
            let (place, message) = (&problem.place, &problem.message);
            return Err(refuse(&format!(
                "komorebi doesn't accept \"{place}\" in it. {message} Correct it in the file of the profile."
            )));
        }

        info!("Uses a profile");
        let outcome = self.replace(
            opened,
            &content,
            &|candidate| self.check(candidate, &path),
            &format!("\"{name}\" is in use now."),
        )?;
        if matches!(outcome, SaveOutcome::Saved { .. }) {
            self.preferences.remember_profile(&path, Some(name));
        }
        Ok(outcome)
    }

    /// Where the open file is, and its content on the disk.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open.
    fn on_disk(&self) -> Result<(PathBuf, Vec<u8>), String> {
        let opened = self.lock();
        let opened = opened.as_ref().ok_or(NOTHING_OPEN)?;
        Ok((opened.path().to_owned(), opened.file().content().to_owned()))
    }

    /// The same, but only of a file that can be used again later.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when no file is open or it has a mistake.
    fn on_disk_without_mistake(&self) -> Result<(PathBuf, Vec<u8>), String> {
        let has_mistake = self
            .lock()
            .as_ref()
            .is_some_and(|opened| opened.settings_on_disk().is_none());
        if has_mistake {
            return Err(HAS_MISTAKE.to_owned());
        }
        self.on_disk()
    }
}

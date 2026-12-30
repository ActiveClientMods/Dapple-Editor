//! Tests that keep settings under a name and switch between them.

use super::super::profiles::ProfileUsage;
use super::*;
use crate::files::SaveOutcome;
use crate::files::comparison::LineKind;
use crate::profiles::Profiles;

/// The settings at work.
const WORK: &str = "{\r\n\t\"border_width\": 1, // mine\r\n\t\"unknown\": 0.50\r\n}\r\n";

/// The profiles next to the file of a test.
fn profiles(place: &Place) -> Profiles {
    Profiles::new(Box::new(WindowsFiles), folder(place))
}

/// The folder with the profiles. It is among the data of Dapple.
fn folder(place: &Place) -> PathBuf {
    place.folder.path().join("data").join("profiles")
}

/// Puts a profile there by hand.
fn put(place: &Place, name: &str, text: &str) {
    fs::create_dir_all(folder(place)).unwrap();
    fs::write(folder(place).join(name), text).unwrap();
}

/// The names of the profiles, and what they have to do with the open file.
fn usages(settings: &Settings, profiles: &Profiles) -> Vec<(String, ProfileUsage)> {
    let list = settings.list_profiles(profiles).unwrap();
    list.into_iter().map(|one| (one.name, one.usage)).collect()
}

/// Pairs of names and usages, as [`usages`] returns them.
fn expected(pairs: &[(&str, ProfileUsage)]) -> Vec<(String, ProfileUsage)> {
    pairs
        .iter()
        .map(|(name, usage)| ((*name).to_owned(), *usage))
        .collect()
}

/// Changes the width of the border and saves it.
fn save(settings: &Settings, width: i32) {
    set(settings, "border_width", json!(width));
    let outcome = settings.save().unwrap();
    assert!(
        matches!(outcome, SaveOutcome::Saved { .. }),
        "It was not saved."
    );
}

/// Settings that were kept as "Work" and then changed, saved and kept as "Games".
fn two(place: &Place) -> (Settings, Profiles) {
    let (settings, profiles) = (place.open(), profiles(place));
    settings.save_as_profile(&profiles, "Work").unwrap();
    save(&settings, 2);
    settings.save_as_profile(&profiles, "Games").unwrap();
    (settings, profiles)
}

/// Two profiles, and "Games" is in use.
mod given_two_profiles {
    use super::*;

    #[test]
    fn when_the_other_one_is_used_then_the_file_has_exactly_its_bytes() {
        let place = Place::with(WORK);
        let (settings, profiles) = two(&place);

        let SaveOutcome::Saved { file, messages, .. } =
            settings.use_profile(&profiles, "Work").unwrap()
        else {
            panic!("It was not used.");
        };

        assert_eq!(place.text(), WORK);
        assert_eq!(file.text, WORK);
        assert_eq!(
            messages,
            ["\"Work\" is in use now. komorebi reads the file again by itself."]
        );
        assert_eq!(
            usages(&settings, &profiles),
            expected(&[
                ("Games", ProfileUsage::Other),
                ("Work", ProfileUsage::InUse)
            ])
        );
        assert!(place.neighbours().is_empty());
    }

    #[test]
    fn when_one_was_used_then_that_can_be_taken_back() {
        let place = Place::with(WORK);
        let (settings, profiles) = two(&place);
        let games = place.text();
        let SaveOutcome::Saved { previous, .. } = settings.use_profile(&profiles, "Work").unwrap()
        else {
            panic!("It was not used.");
        };

        settings.restore(previous).unwrap();

        assert_eq!(place.text(), games);
        assert_eq!(
            usages(&settings, &profiles),
            expected(&[
                ("Games", ProfileUsage::InUse),
                ("Work", ProfileUsage::Other)
            ])
        );
    }

    #[test]
    fn when_something_is_saved_later_then_the_profile_stays_and_is_marked() {
        let place = Place::with(WORK);
        let (settings, profiles) = two(&place);
        settings.use_profile(&profiles, "Work").unwrap();

        save(&settings, 3);

        assert_eq!(
            usages(&settings, &profiles),
            expected(&[
                ("Games", ProfileUsage::Other),
                ("Work", ProfileUsage::Changed)
            ])
        );
        let kept = fs::read_to_string(folder(&place).join("Work.json")).unwrap();
        assert_eq!(kept, WORK);

        settings.update_profile(&profiles, "Work").unwrap();

        let kept = fs::read_to_string(folder(&place).join("Work.json")).unwrap();
        assert_eq!(kept, place.text());
        assert_eq!(
            usages(&settings, &profiles)[1].1,
            ProfileUsage::InUse,
            "It has the new content."
        );
    }

    #[test]
    fn when_an_older_version_is_restored_then_no_profile_is_marked_as_changed() {
        let place = Place::with(WORK);
        let (settings, profiles) = two(&place);
        save(&settings, 3);
        save(&settings, 4);
        let newest = settings.versions().unwrap().list().unwrap()[0].id;

        settings.restore(newest).unwrap();

        assert_eq!(
            usages(&settings, &profiles),
            expected(&[
                ("Games", ProfileUsage::Other),
                ("Work", ProfileUsage::Other)
            ])
        );
    }

    #[test]
    fn when_one_is_compared_then_the_lines_that_would_change_are_shown() {
        let place = Place::with(WORK);
        let (settings, profiles) = two(&place);
        let parts = settings.compare_with_profile(&profiles, "Work").unwrap();
        let added: Vec<_> = parts[0]
            .iter()
            .filter(|line| line.kind == LineKind::Added)
            .map(|line| line.text.as_str())
            .collect();
        assert_eq!(added, ["\t\"border_width\": 1, // mine"]);
    }

    #[test]
    fn when_the_one_in_use_is_renamed_and_the_file_changes_then_it_is_still_known() {
        let place = Place::with(WORK);
        let (settings, profiles) = two(&place);
        settings.rename_profile(&profiles, "Games", "Play").unwrap();
        save(&settings, 3);
        assert_eq!(
            usages(&settings, &profiles),
            expected(&[
                ("Play", ProfileUsage::Changed),
                ("Work", ProfileUsage::Other)
            ])
        );
    }

    #[test]
    fn when_the_one_in_use_is_deleted_then_the_file_stays() {
        let place = Place::with(WORK);
        let (settings, profiles) = two(&place);
        let before = place.text();
        settings.delete_profile(&profiles, "Games").unwrap();
        assert_eq!(place.text(), before);
        assert_eq!(
            usages(&settings, &profiles),
            expected(&[("Work", ProfileUsage::Other)])
        );
        let sentence = settings.use_profile(&profiles, "Games").unwrap_err();
        assert!(sentence.contains("isn't there any more"), "{sentence}");
    }

    #[test]
    fn when_both_have_the_same_content_then_only_the_last_one_is_in_use() {
        let place = Place::with(WORK);
        let (settings, profiles) = two(&place);
        settings.save_as_profile(&profiles, "Also games").unwrap();
        assert_eq!(
            usages(&settings, &profiles),
            expected(&[
                ("Also games", ProfileUsage::InUse),
                ("Games", ProfileUsage::Other),
                ("Work", ProfileUsage::Other)
            ])
        );
    }

    #[test]
    fn when_the_file_changed_on_the_disk_then_nothing_is_overwritten() {
        let place = Place::with(WORK);
        let (settings, profiles) = two(&place);
        place.overwrite("{ \"theirs\": 1 }");
        assert_eq!(
            settings.use_profile(&profiles, "Work"),
            Ok(SaveOutcome::ChangedOnDisk)
        );
        assert_eq!(place.text(), "{ \"theirs\": 1 }");
    }
}

/// Changes that are not saved yet.
mod given_changes_that_wait {
    use super::*;

    #[test]
    fn when_the_settings_are_kept_then_the_profile_has_what_is_on_the_disk() {
        let place = Place::with(WORK);
        let (settings, profiles) = (place.open(), profiles(&place));
        set(&settings, "border_width", json!(9));
        settings.save_as_profile(&profiles, "Work").unwrap();
        let kept = fs::read_to_string(folder(&place).join("Work.json")).unwrap();
        assert_eq!(kept, WORK);
        assert!(settings.has_changes());
    }
}

/// Profiles that somebody else wrote.
mod given_a_profile_with_a_problem {
    use super::*;

    /// Tries to use a profile with this text. Returns the reason why that fails.
    fn refusal(text: &str) -> String {
        let place = Place::with(WORK);
        put(&place, "Theirs.json", text);
        let settings = place.open();
        let sentence = settings
            .use_profile(&profiles(&place), "Theirs")
            .unwrap_err();
        assert_eq!(place.text(), WORK, "Nothing may change.");
        assert!(place.neighbours().is_empty());
        sentence
    }

    #[test]
    fn when_it_is_used_then_the_reason_is_told_and_the_file_stays() {
        for (text, reason) in [
            ("{ \"a\": ", "\"Theirs\" can't be used."),
            ("[1]", "It holds no settings."),
            ("{ \"border_width\": -1 }", "\"border_width\" in it."),
            ("{ \"b\": \"refuse me\" }", "I said so"),
        ] {
            let sentence = refusal(text);
            assert!(sentence.contains(reason), "{sentence}");
        }
    }

    #[test]
    fn when_the_file_already_has_the_same_problem_then_it_can_be_used() {
        let place = Place::with("{ \"border_width\": -1 }");
        put(&place, "Theirs.json", "{ \"border_width\": -2 }");
        let settings = place.open();
        settings.use_profile(&profiles(&place), "Theirs").unwrap();
        assert_eq!(place.text(), "{ \"border_width\": -2 }");
    }
}

/// A file that has to be corrected first.
mod given_a_file_with_a_mistake {
    use super::*;

    #[test]
    fn when_it_should_be_kept_then_the_user_hears_why_not() {
        let place = Place::with("{ \"a\": ");
        let (settings, profiles) = (place.open(), profiles(&place));
        assert_eq!(
            settings.save_as_profile(&profiles, "Work"),
            Err(HAS_MISTAKE.to_owned())
        );
        assert!(settings.list_profiles(&profiles).unwrap().is_empty());
    }

    #[test]
    fn when_a_profile_is_used_then_the_file_is_fine_again() {
        let place = Place::with("{ \"a\": ");
        put(&place, "Work.json", WORK);
        let settings = place.open();
        settings.use_profile(&profiles(&place), "Work").unwrap();
        assert_eq!(place.text(), WORK);
    }
}

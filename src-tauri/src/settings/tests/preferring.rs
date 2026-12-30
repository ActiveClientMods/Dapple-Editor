//! What the preferences of Dapple change.

use super::*;
use crate::preferences::{Preferences, StartFile};

/// Another file than the one that komorebi uses was open last, and the user wants it again.
mod given_that_the_last_file_should_open {
    use super::*;

    /// Opens another file, starts Dapple again and lets it find a file.
    fn start_again(place: &Place, prepare: impl FnOnce(&Path)) -> PathBuf {
        let other = place.folder.path().join("other.json");
        fs::write(&other, "{}").unwrap();
        let settings = place.open();
        settings.open(&other).unwrap();
        let wanted = Preferences {
            start_file: StartFile::Last,
            ..Preferences::default()
        };
        place.preferences().change(wanted).unwrap();
        prepare(&other);

        let settings = place.settings(Some(place.path.clone()), true);
        settings.find().unwrap();
        settings.path().unwrap()
    }

    #[test]
    fn when_dapple_starts_again_then_it_is_open() {
        let place = Place::with("{}");
        let found = start_again(&place, |_| {});
        assert_eq!(found, place.folder.path().join("other.json"));
    }

    #[test]
    fn when_it_is_gone_then_the_one_that_komorebi_uses_is_open() {
        let place = Place::with("{}");
        let found = start_again(&place, |other| fs::remove_file(other).unwrap());
        assert_eq!(found, place.path);
    }
}

/// The user wants fewer backups than usual.
mod given_a_limit_for_backups {
    use super::*;

    #[test]
    fn when_the_file_is_saved_often_then_the_oldest_ones_go_but_not_the_first() {
        let place = Place::with("{ \"a\": 0 }");
        let wanted = Preferences {
            kept_backups: 2,
            ..Preferences::default()
        };
        place.preferences().change(wanted).unwrap();
        let settings = place.open();
        for value in 1..=5 {
            set(&settings, "a", json!(value));
            settings.save().unwrap();
        }
        let are_first: Vec<_> = settings.versions().unwrap().list().unwrap();
        let are_first: Vec<_> = are_first.iter().map(|one| one.is_first).collect();
        assert_eq!(are_first, [false, false, true]);
    }
}

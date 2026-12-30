//! Checking the whole file.

use super::*;

/// A file with a wrong value and a name that nobody knows.
mod given_a_doubtful_file {
    use super::*;

    #[test]
    fn when_it_is_checked_then_everything_has_its_line_from_top_to_bottom() {
        let place = Place::with("{\n  \"a\": 1,\n\n  \"border_width\": -1\n}");
        let check = place.open().check_whole().unwrap();
        let found: Vec<_> = check
            .findings
            .iter()
            .map(|one| (one.line, one.place.as_str(), one.is_problem))
            .collect();
        assert_eq!(found, [(2, "a", false), (4, "border_width", true)]);
        assert_eq!(check.version, "1.2.3");
    }

    #[test]
    fn when_a_change_corrects_it_then_nothing_is_found_there_before_it_is_saved() {
        let place = Place::with("{\n  \"border_width\": -1\n}");
        let settings = place.open();
        set(&settings, "border_width", json!(4));
        assert_eq!(settings.check_whole().unwrap().findings, []);
    }
}

/// A file that nobody can read.
mod given_a_file_with_a_mistake {
    use super::*;

    #[test]
    fn when_it_is_checked_then_the_user_hears_that_it_has_to_be_corrected() {
        let settings = Place::with("{ nothing").open();
        assert_eq!(settings.check_whole(), Err(HAS_MISTAKE.to_owned()));
    }
}

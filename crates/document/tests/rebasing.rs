//! Making the same changes in a file that somebody else changed in the meantime.

// Only the functions with #[test] may use this by default
#![allow(clippy::unwrap_used)]

mod support;

use document::{Document, Draft};
use serde_json::json;
use support::{draft, insert, path, remove, set};

/// Moves the changes to another text. Returns the new text, and the places of what was lost.
fn rebase(draft: &Draft, newer: &str) -> (String, Vec<String>) {
    let rebased = draft.rebase(Document::from_bytes(newer.as_bytes()).unwrap());
    let lost = rebased.lost.iter().map(|change| change.path.to_string());
    (rebased.draft.document().text().to_owned(), lost.collect())
}

/// Somebody else changed another setting.
mod given_another_place_changed {
    use super::*;

    #[test]
    fn when_the_changes_are_moved_then_both_are_there_and_all_can_be_undone() {
        let mut draft = draft("{ \"a\": 1, \"b\": 2 } // old");
        set(&mut draft, "a", json!(5)).unwrap();
        set(&mut draft, "c.d", json!(6)).unwrap();
        let newer = "{\n  \"b\": 9,\n  \"a\": 1\n} // new";

        let mut rebased = draft.rebase(Document::from_bytes(newer.as_bytes()).unwrap());

        assert_eq!(rebased.lost, []);
        assert_eq!(
            rebased.draft.document().value(),
            json!({ "b": 9, "a": 5, "c": { "d": 6 } })
        );
        assert!(rebased.draft.document().text().ends_with("} // new"));
        rebased.draft.undo();
        rebased.draft.undo();
        assert_eq!(rebased.draft.document().text(), newer);
    }

    #[test]
    fn when_the_list_is_as_before_then_edits_inside_of_it_keep_its_comments() {
        let mut draft = draft("{ \"l\": [1, 2 /* two */, 3] }");
        remove(&mut draft, "l.0").unwrap();
        insert(&mut draft, "l.2", json!(4)).unwrap();
        let (text, lost) = rebase(&draft, "{ \"a\": 1, \"l\": [1, 2 /* two */, 3] }");
        assert_eq!(text, "{ \"a\": 1, \"l\": [2 /* two */, 3, 4] }");
        assert!(lost.is_empty());
    }

    #[test]
    fn when_a_change_was_undone_then_it_is_not_made_again() {
        let mut draft = draft("{ \"a\": 1 }");
        set(&mut draft, "a", json!(5)).unwrap();
        draft.undo();
        assert_eq!(
            rebase(&draft, "{ \"a\": 1, \"b\": 2 }").0,
            "{ \"a\": 1, \"b\": 2 }"
        );
    }
}

/// Somebody else made the same change.
mod given_the_same_change {
    use super::*;

    #[test]
    fn when_the_changes_are_moved_then_nothing_is_lost() {
        let mut draft = draft("{ \"a\": 1, \"b\": 2 }");
        set(&mut draft, "a", json!(5)).unwrap();
        remove(&mut draft, "b").unwrap();
        assert_eq!(
            rebase(&draft, "{ \"a\": 5 }"),
            ("{ \"a\": 5 }".to_owned(), vec![])
        );
    }
}

/// Somebody else changed the same setting, or something around it.
mod given_the_same_place_changed {
    use super::*;

    #[test]
    fn when_the_changes_are_moved_then_the_others_win_and_the_lost_one_is_named() {
        let mut draft = draft("{ \"a\": 1, \"b\": 2 }");
        set(&mut draft, "a", json!(5)).unwrap();
        set(&mut draft, "b", json!(6)).unwrap();
        let newer = Document::from_bytes(b"{ \"a\": 9, \"b\": 2 }").unwrap();

        let rebased = draft.rebase(newer);

        assert_eq!(rebased.draft.document().text(), "{ \"a\": 9, \"b\": 6 }");
        assert_eq!(rebased.lost.len(), 1);
        assert_eq!(rebased.lost[0].path, path("a"));
        assert_eq!(rebased.lost[0].after, Some(json!(5)));
    }

    #[test]
    fn when_the_list_has_other_elements_then_no_edit_hits_the_wrong_one() {
        let mut draft = draft("{ \"l\": [{ \"n\": 1 }, { \"n\": 1 }] }");
        set(&mut draft, "l.1.n", json!(5)).unwrap();
        let newer = "{ \"l\": [{ \"n\": 7 }, { \"n\": 1 }, { \"n\": 1 }] }";
        assert_eq!(
            rebase(&draft, newer),
            (newer.to_owned(), vec!["l[1].n".to_owned()])
        );
    }

    #[test]
    fn when_only_a_part_of_a_replaced_group_differs_then_the_group_is_not_mixed() {
        let mut draft = draft("{ \"t\": { \"p\": \"A\", \"n\": 1 } }");
        set(&mut draft, "t", json!({ "p": "B", "m": 1 })).unwrap();
        set(&mut draft, "t.m", json!(2)).unwrap();
        let newer = "{ \"t\": { \"p\": \"C\", \"n\": 1 } }";
        let (text, lost) = rebase(&draft, newer);
        assert_eq!(text, newer);
        assert_eq!(lost, ["t.p", "t.n", "t.m"]);
    }

    #[test]
    fn when_the_group_around_it_is_no_group_any_more_then_the_change_is_lost() {
        let mut draft = draft("{ \"g\": {} }");
        set(&mut draft, "g.a", json!(1)).unwrap();
        assert_eq!(
            rebase(&draft, "{ \"g\": 3 }"),
            ("{ \"g\": 3 }".to_owned(), vec!["g.a".to_owned()])
        );
    }
}

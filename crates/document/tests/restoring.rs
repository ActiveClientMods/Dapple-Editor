//! Bringing single places back to how they were in the original.

mod support;

use document::{Draft, Edit, EditError};
use serde_json::json;
use support::{draft, insert, path, remove, set};

/// Brings a place back.
fn restore(draft: &mut Draft, at: &str) -> Result<(), EditError> {
    draft.apply(Edit::Restore { path: path(at) })
}

#[test]
fn given_a_removed_list_with_comments_when_it_is_restored_then_its_text_is_as_before() {
    let text = "{ \"a\": 1, \"l\": [1, /* two */ 2.50], \"b\": 2 }";
    let mut draft = draft(text);
    remove(&mut draft, "l").unwrap();
    restore(&mut draft, "l").unwrap();
    assert_eq!(draft.document().text(), text);
}

#[test]
fn given_a_list_with_other_elements_when_it_is_restored_then_its_text_is_as_before() {
    let text = "{ \"l\": [1, /* two */ 2, 3 // three\n] }";
    let mut draft = draft(text);
    remove(&mut draft, "l.1").unwrap();
    insert(&mut draft, "l.0", json!(9)).unwrap();
    set(&mut draft, "l.2", json!(8)).unwrap();
    restore(&mut draft, "l").unwrap();
    assert_eq!(draft.document().text(), text);
}

#[test]
fn given_two_changes_when_one_is_restored_then_the_other_stays_and_undo_still_works() {
    let mut draft = draft("{ \"g\": { \"x\": 1, \"y\": 2 } }");
    set(&mut draft, "g.x", json!(5)).unwrap();
    set(&mut draft, "g.y", json!(6)).unwrap();
    restore(&mut draft, "g.x").unwrap();
    assert_eq!(draft.document().text(), "{ \"g\": { \"x\": 1, \"y\": 6 } }");
    draft.undo();
    assert_eq!(draft.document().text(), "{ \"g\": { \"x\": 5, \"y\": 6 } }");
}

#[test]
fn given_an_element_that_was_replaced_when_it_is_restored_then_its_comments_are_back() {
    let text = "{ \"l\": [{ \"n\": 1 /* one */ }, { \"n\": 2 }] }";
    let mut draft = draft(text);
    remove(&mut draft, "l.0").unwrap();
    insert(&mut draft, "l.1", json!({ "n": 3 })).unwrap();
    restore(&mut draft, "l.0").unwrap();
    restore(&mut draft, "l.1").unwrap();
    assert_eq!(draft.document().text(), text);
}

#[test]
fn given_an_added_group_when_it_is_restored_then_it_is_gone() {
    let mut draft = draft("{ \"a\": 1 }");
    set(&mut draft, "g.x", json!(5)).unwrap();
    restore(&mut draft, "g").unwrap();
    assert_eq!(draft.document().text(), "{ \"a\": 1 }");
}

#[test]
fn given_a_place_that_never_was_when_it_is_restored_then_that_fails() {
    assert!(restore(&mut draft("{}"), "a").is_err());
}

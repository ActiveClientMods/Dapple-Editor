//! Finding what differs from the original.

mod support;

use document::Change;
use serde_json::{Value, json};
use support::{draft, insert, path, remove, set};

/// A change at a place.
fn change(at: &str, before: Option<Value>, after: Option<Value>) -> Change {
    Change {
        path: path(at),
        before,
        after,
    }
}

#[test]
fn given_no_edit_when_the_changes_are_asked_for_then_there_are_none() {
    assert_eq!(draft("{ \"a\": [1, { \"b\": null }] }").changes(), []);
}

#[test]
fn given_edits_in_groups_when_the_changes_are_asked_for_then_each_setting_is_one() {
    let mut draft = draft("{ \"a\": { \"x\": 1, \"y\": 2 }, \"old\": true }");
    set(&mut draft, "new.z", json!(3)).unwrap();
    set(&mut draft, "a.y", json!(5)).unwrap();
    remove(&mut draft, "old").unwrap();
    assert_eq!(
        draft.changes(),
        [
            change("a.y", Some(json!(2)), Some(json!(5))),
            change("old", Some(json!(true)), None),
            change("new", None, Some(json!({ "z": 3 }))),
        ]
    );
}

#[test]
fn given_edits_in_lists_when_the_changes_are_asked_for_then_only_another_length_counts_as_a_whole()
{
    let mut draft = draft("{ \"a\": [{ \"x\": 1 }, { \"x\": 2 }], \"b\": [1] }");
    set(&mut draft, "a.1.x", json!(3)).unwrap();
    insert(&mut draft, "b.1", json!(2)).unwrap();
    assert_eq!(
        draft.changes(),
        [
            change("a.1.x", Some(json!(2)), Some(json!(3))),
            change("b", Some(json!([1])), Some(json!([1, 2]))),
        ]
    );
}

#[test]
fn given_a_change_when_it_is_taken_back_by_hand_then_there_is_none() {
    let mut draft = draft("{ \"a\": 1 }");
    set(&mut draft, "a", json!(2)).unwrap();
    set(&mut draft, "a", json!(1)).unwrap();
    assert_eq!(draft.changes(), []);
}

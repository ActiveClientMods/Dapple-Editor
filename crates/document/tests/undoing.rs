//! Taking changes back.

mod support;

use serde_json::json;
use support::{draft, remove, set};

#[test]
fn given_two_changes_when_they_are_undone_and_redone_then_every_text_comes_back() {
    let mut draft = draft("{ \"a\": 1, \"b\": 2 }");
    set(&mut draft, "a", json!(5)).unwrap();
    remove(&mut draft, "b").unwrap();

    draft.undo();
    assert_eq!(draft.document().text(), "{ \"a\": 5, \"b\": 2 }");
    draft.undo();
    assert_eq!(draft.document().text(), draft.original().text());
    assert!(!draft.can_undo());

    draft.redo();
    draft.redo();
    assert_eq!(draft.document().text(), "{ \"a\": 5 }");
    assert!(!draft.can_redo());
}

#[test]
fn given_an_undone_change_when_something_else_changes_then_it_can_not_come_back() {
    let mut draft = draft("{ \"a\": 1 }");
    set(&mut draft, "a", json!(2)).unwrap();
    draft.undo();
    set(&mut draft, "a", json!(3)).unwrap();
    assert!(!draft.can_redo());
}

#[test]
fn given_a_value_when_it_is_set_to_itself_then_there_is_nothing_to_undo() {
    let mut draft = draft("{ \"a\": 1 }");
    set(&mut draft, "a", json!(1)).unwrap();
    assert!(!draft.can_undo());
}

#[test]
fn given_no_change_when_undo_and_redo_are_used_then_nothing_happens() {
    let mut draft = draft("{ \"a\": 1 }");
    draft.undo();
    draft.redo();
    assert_eq!(draft.document().text(), "{ \"a\": 1 }");
}

//! Bringing single places back to how they were in the original.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

mod support;

use document::{Draft, Step};
use serde_json::json;
use support::{draft, insert, path, remove, restore, set};

/// The names of an object in the order of the text.
fn names(draft: &Draft, at: &str) -> Vec<String> {
    let value = draft.document().value();
    let object = path(at)
        .steps()
        .iter()
        .fold(&value, |value, step| match step {
            Step::Name(name) => &value[name.as_str()],
            Step::Index(index) => &value[*index],
        });
    object.as_object().unwrap().keys().cloned().collect()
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
fn given_an_element_that_moved_back_when_the_one_before_it_is_restored_then_its_names_keep_their_order()
 {
    let mut draft = draft(r#"[null, null, {"d e": null, "a": null}, {}]"#);
    remove(&mut draft, "3").unwrap();
    insert(&mut draft, "0", json!(null)).unwrap();
    set(&mut draft, "3", json!({ "\u{e4}": null, "d e": null })).unwrap();
    let before = names(&draft, "3");
    restore(&mut draft, "2").unwrap();
    assert_eq!(names(&draft, "3"), before);
}

#[test]
fn given_a_restored_rule_that_changed_when_the_one_before_it_is_restored_then_its_names_keep_their_order()
 {
    let mut draft = draft(r#"[{"id": "a"}, {"id": "b", "kind": "Exe"}, {"id": "c"}]"#);
    remove(&mut draft, "0").unwrap();
    insert(&mut draft, "2", json!({ "id": "new" })).unwrap();
    restore(&mut draft, "1").unwrap();
    remove(&mut draft, "1.id").unwrap();
    set(&mut draft, "1.id", json!("z")).unwrap();
    let before = names(&draft, "1");
    restore(&mut draft, "0").unwrap();
    assert_eq!(names(&draft, "1"), before);
}

#[test]
fn given_a_rule_that_moved_when_its_old_place_is_restored_then_both_have_the_comment() {
    let mut draft = draft(r#"[{ "id": "a" }, { "id": "b" /* why */, "x": 1e3 }, { "id": "c" }]"#);
    remove(&mut draft, "0").unwrap();
    insert(&mut draft, "2", json!({ "id": "new" })).unwrap();
    restore(&mut draft, "1").unwrap();
    assert_eq!(
        draft.document().text(),
        r#"[{ "id": "b" /* why */, "x": 1e3 }, { "id": "b" /* why */, "x": 1e3 }, { "id": "new" } ]"#
    );
}

#[test]
fn given_two_removed_rules_when_the_second_one_is_restored_then_its_comment_is_back() {
    let mut draft = draft(
        "[\n  { \"id\": \"a\" },\n  {\n    // why\n    \"id\": \"b\"\n  },\n  { \"id\": \"c\" },\n  { \"id\": \"d\" }\n]",
    );
    remove(&mut draft, "0").unwrap();
    remove(&mut draft, "0").unwrap();
    insert(&mut draft, "2", json!(1)).unwrap();
    insert(&mut draft, "3", json!(2)).unwrap();
    restore(&mut draft, "1").unwrap();
    assert_eq!(
        draft.document().text(),
        "[\n  { \"id\": \"c\" },\n  {\n    // why\n    \"id\": \"b\"\n  },\n  1,\n  2\n]"
    );
}

#[test]
fn given_a_restored_rule_out_of_order_when_it_changes_then_its_comment_stays() {
    let mut draft = draft(r#"[{ "id": "a" }, { "id": "b" /* why */, "x": 1e3 }, { "id": "c" }]"#);
    remove(&mut draft, "0").unwrap();
    insert(&mut draft, "2", json!(1)).unwrap();
    restore(&mut draft, "1").unwrap();
    set(&mut draft, "1.id", json!("z")).unwrap();
    assert!(
        draft
            .document()
            .text()
            .contains(r#"{ "id": "z" /* why */, "x": 1e3 }"#)
    );
}

#[test]
fn given_a_list_inside_of_an_element_that_moved_when_it_is_restored_then_it_has_its_own_comments() {
    let mut draft = draft(
        r#"[{ "l": [{ "n": 1 /* one */ }, { "n": 2 }] }, { "l": [{ "n": 3 /* three */ }] }]"#,
    );
    remove(&mut draft, "0").unwrap();
    insert(&mut draft, "1", json!({ "l": [] })).unwrap();
    restore(&mut draft, "0.l").unwrap();
    assert_eq!(
        draft.document().text(),
        r#"[{ "l": [{ "n": 1 /* one */ }, { "n": 2 }] }, { "l": [] } ]"#
    );
}

#[test]
fn given_an_element_that_moved_when_its_last_difference_is_restored_then_it_has_its_own_comments() {
    let mut draft = draft(r#"[{ "id": "a" /* one */ }, { "id": "b" /* two */, "x": 1 }]"#);
    remove(&mut draft, "0").unwrap();
    insert(&mut draft, "1", json!({ "id": "new" })).unwrap();
    restore(&mut draft, "0.id").unwrap();
    restore(&mut draft, "0.x").unwrap();
    assert_eq!(
        draft.document().text(),
        r#"[{ "id": "a" /* one */ }, { "id": "new" } ]"#
    );
}

#[test]
fn given_an_added_element_when_a_group_of_the_original_is_restored_in_it_then_its_comments_are_back()
 {
    let mut draft = draft(r#"[{ "g": { "x": 1e3 /* one */ }, "y": 1 }]"#);
    remove(&mut draft, "0").unwrap();
    insert(&mut draft, "0", json!({ "y": 2 })).unwrap();
    restore(&mut draft, "0.g").unwrap();
    let text = draft.document().text();
    assert!(text.contains(r#"{ "x": 1e3 /* one */ }"#), "{text}");
    set(&mut draft, "0.g.x", json!(5)).unwrap();
    let text = draft.document().text();
    assert!(text.contains(r#"{ "x": 5 /* one */ }"#), "{text}");
}

#[test]
fn given_a_restored_list_in_an_element_that_moved_when_an_element_of_it_goes_then_the_right_comments_stay()
 {
    let mut draft = draft(
        r#"[{ "l": [{ "n": 1 /* one */ }, { "n": 2 /* two */ }] }, { "l": [{ "n": 3 /* three */ }] }]"#,
    );
    remove(&mut draft, "0").unwrap();
    insert(&mut draft, "1", json!({ "l": [] })).unwrap();
    restore(&mut draft, "0.l").unwrap();
    remove(&mut draft, "0.l.0").unwrap();
    let text = draft.document().text();
    assert!(
        text.contains(r#"{ "l": [{ "n": 2 /* two */ }] }"#),
        "{text}"
    );
}

#[test]
fn given_an_added_group_when_it_is_restored_then_it_is_gone() {
    let mut draft = draft("{ \"a\": 1 }");
    set(&mut draft, "g.x", json!(5)).unwrap();
    restore(&mut draft, "g").unwrap();
    assert_eq!(draft.document().text(), "{ \"a\": 1 }");
}

#[test]
fn given_an_added_element_with_a_group_of_the_original_when_its_only_value_is_restored_then_the_group_stays()
 {
    let mut draft = draft(r#"[{"c": {"b": 1}}]"#);
    insert(&mut draft, "1", json!({ "c": { "a": 2 } })).unwrap();
    remove(&mut draft, "0").unwrap();
    restore(&mut draft, "0.c.a").unwrap();
    assert_eq!(draft.document().value(), json!([{ "c": {} }]));
}

#[test]
fn given_a_place_that_never_was_when_it_is_restored_then_that_fails() {
    assert!(restore(&mut draft("{}"), "a").is_err());
}

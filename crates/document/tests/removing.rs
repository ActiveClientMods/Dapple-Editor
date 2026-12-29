//! Removing names from objects and elements from lists.

mod support;

use document::EditError;
use serde_json::json;
use support::{after_remove, draft, insert, path, remove, set};

#[test]
fn given_values_on_their_own_lines_when_one_is_removed_then_its_line_goes() {
    let text = "{\r\n\t\"a\": 1,\r\n\t\"b\": {\r\n\t\t\"c\": 1\r\n\t},\r\n\t\"d\": 3\r\n}";
    assert_eq!(
        after_remove(text, "b"),
        "{\r\n\t\"a\": 1,\r\n\t\"d\": 3\r\n}"
    );
    assert_eq!(
        after_remove(text, "d"),
        "{\r\n\t\"a\": 1,\r\n\t\"b\": {\r\n\t\t\"c\": 1\r\n\t}\r\n}"
    );
}

#[test]
fn given_values_on_one_line_when_one_is_removed_then_no_extra_space_is_left() {
    let text = "{ \"a\": 1, \"b\": 2, \"c\": 3 }";
    assert_eq!(after_remove(text, "a"), "{ \"b\": 2, \"c\": 3 }");
    assert_eq!(after_remove(text, "b"), "{ \"a\": 1, \"c\": 3 }");
    assert_eq!(after_remove(text, "c"), "{ \"a\": 1, \"b\": 2 }");
    assert_eq!(after_remove("[1, 2]", "0"), "[2]");
    assert_eq!(after_remove("[1,2]", "1"), "[1]");
}

#[test]
fn given_comments_when_a_value_is_removed_then_all_comments_around_it_stay() {
    assert_eq!(
        after_remove(
            "{\n  // above\n  \"a\": 1, // behind\n  \"b\": 2 // last\n}",
            "a"
        ),
        "{\n  // above\n  // behind\n  \"b\": 2 // last\n}"
    );
    assert_eq!(
        after_remove("{\n  \"a\": 1, // first\n  \"b\": 2 // last\n}", "b"),
        "{\n  \"a\": 1 // first\n  // last\n}"
    );
}

#[test]
fn given_a_comma_after_the_last_value_when_the_last_value_is_removed_then_that_style_stays() {
    assert_eq!(
        after_remove("{\n  \"a\": 1,\n  \"b\": 2,\n}", "b"),
        "{\n  \"a\": 1,\n}"
    );
}

#[test]
fn given_the_only_value_when_it_is_removed_then_empty_brackets_are_left() {
    assert_eq!(after_remove("{\n  \"a\": 1\n}\n", "a"), "{}\n");
    assert_eq!(after_remove("{ \"a\": [1, 2] }", "a"), "{}");
}

#[test]
fn given_a_name_that_occurs_twice_when_it_is_removed_then_both_go() {
    assert_eq!(
        after_remove("{ \"a\": 1, \"b\": 2, \"a\": 3 }", "a"),
        "{ \"b\": 2 }"
    );
}

#[test]
fn given_similar_rules_when_one_is_removed_then_the_comments_of_the_others_stay() {
    let text =
        "[\n  { \"id\": 1 /* one */ },\n  { \"id\": 1 /* two */ },\n  { \"id\": 1 /* three */ }\n]";
    let mut draft = draft(text);
    set(&mut draft, "1.id", json!(5)).unwrap();
    remove(&mut draft, "0").unwrap();
    assert_eq!(
        draft.document().text(),
        "[\n  { \"id\": 5 /* two */ },\n  { \"id\": 1 /* three */ }\n]"
    );
}

#[test]
fn given_a_new_object_when_its_only_value_is_removed_again_then_the_text_is_the_original() {
    for text in ["{ \"a\": 1 }", "{ \"a\": 1, \"colours\": null }"] {
        let mut draft = draft(text);
        set(&mut draft, "colours.single", json!(1)).unwrap();
        remove(&mut draft, "colours.single").unwrap();
        assert_eq!(draft.document().text(), text);
    }
}

#[test]
fn given_an_object_of_the_original_when_its_only_value_is_removed_then_the_empty_object_stays() {
    assert_eq!(
        after_remove("{ \"colours\": { \"single\": 1 } }", "colours.single"),
        "{ \"colours\": {} }"
    );
}

#[test]
fn given_a_removed_element_when_a_new_one_is_added_in_its_place_then_the_others_keep_their_text() {
    let mut draft = draft("[ 1.0, 2.0, 3.0 ]");
    remove(&mut draft, "1").unwrap();
    insert(&mut draft, "1", json!(9)).unwrap();
    assert_eq!(draft.document().text(), "[ 1.0, 9, 3.0 ]");
}

#[test]
fn given_no_such_place_when_it_is_removed_then_nothing_changes() {
    let mut draft = draft("{ \"a\": [1] }");
    for place in ["b", "a.1", "a.0.x", ""] {
        let error = remove(&mut draft, place).unwrap_err();
        assert_eq!(error, EditError::NoSuchPlace { path: path(place) });
    }
    assert!(!draft.is_changed());
}

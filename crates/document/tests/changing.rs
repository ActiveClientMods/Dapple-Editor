//! Changing a value that is already in the file.

mod support;

use document::EditError;
use serde_json::json;
use support::{after_set, draft, path, set};

#[test]
fn given_a_value_when_it_changes_then_only_its_text_changes() {
    let text =
        "{\r\n\t\"a\" :  1 , // about a\r\n    \"b\": [ 0.50,1e3 ],\n  \"unknown\": null\r\n}\r\n";
    assert_eq!(
        after_set(text, "a", json!(9)),
        text.replace("  1 ,", "  9 ,")
    );
    assert_eq!(
        after_set(text, "b.1", json!(0.25)),
        text.replace("1e3", "0.25")
    );
}

#[test]
fn given_a_number_when_it_is_set_to_the_same_number_then_its_spelling_stays() {
    let text = "{ \"a\": 0.50, \"b\": 1e3 }";
    assert_eq!(after_set(text, "a", json!(0.5)), text);
    assert_eq!(after_set(text, "b", json!(1000.0)), text);
}

#[test]
fn given_a_changed_value_when_it_is_set_back_then_the_text_is_the_original() {
    let text = "{ \"a\": 0.50, \"b\": { /* why */ \"c\": [ 1,2 ] } }";
    let mut draft = draft(text);
    set(&mut draft, "a", json!(0.7)).unwrap();
    set(&mut draft, "b", json!(true)).unwrap();
    set(&mut draft, "b", json!({ "c": [1, 2] })).unwrap();
    set(&mut draft, "a", json!(0.5)).unwrap();
    assert_eq!(draft.document().text(), text);
    assert!(!draft.is_changed());
}

#[test]
fn given_a_name_that_occurs_twice_when_it_changes_then_only_the_last_one_changes() {
    let text = "{ \"a\": 1, \"a\": 2 }";
    assert_eq!(after_set(text, "a", json!(3)), "{ \"a\": 1, \"a\": 3 }");
}

#[test]
fn given_a_list_when_it_is_set_as_a_whole_then_equal_elements_keep_their_text() {
    let text = "{ \"ratios\": [0.30, /* second */ 0.40, 0.30] }";
    assert_eq!(
        after_set(text, "ratios", json!([0.3, 0.5, 0.3])),
        "{ \"ratios\": [0.30, /* second */ 0.5, 0.30] }"
    );
    assert_eq!(
        after_set(text, "ratios", json!([0.3, 0.4])),
        "{ \"ratios\": [0.30, /* second */ 0.40] }"
    );
    assert_eq!(
        after_set(text, "ratios", json!([0.3, 0.4, 0.3, 0.2])),
        "{ \"ratios\": [0.30, /* second */ 0.40, 0.30, 0.2] }"
    );
}

#[test]
fn given_a_value_when_it_becomes_an_object_then_it_is_written_like_the_file() {
    let text = "{\r\n\t\"a\": 1,\r\n\t\"b\": 2\r\n}";
    assert_eq!(
        after_set(text, "a", json!({ "x": 1, "y": [1, 2] })),
        "{\r\n\t\"a\": {\r\n\t\t\"x\": 1,\r\n\t\t\"y\": [1, 2]\r\n\t},\r\n\t\"b\": 2\r\n}"
    );
    assert_eq!(
        after_set("{\"a\":1}", "a", json!({ "x": 1, "y": 2 })),
        "{\"a\":{\"x\":1,\"y\":2}}"
    );
}

#[test]
fn given_text_with_special_characters_when_it_is_set_then_it_is_escaped() {
    assert_eq!(
        after_set("{\"a\": 1}", "a", json!("C:\\x \"\u{e4}\"\n")),
        "{\"a\": \"C:\\\\x \\\"\u{e4}\\\"\\n\"}"
    );
}

#[test]
fn given_no_such_place_when_it_is_set_then_nothing_changes() {
    let text = "{ \"a\": [1], \"b\": 2 }";
    for place in ["a.1", "a.name", "b.name", "0"] {
        let mut draft = draft(text);
        let error = set(&mut draft, place, json!(5)).unwrap_err();
        assert_eq!(error, EditError::NoSuchPlace { path: path(place) });
        assert_eq!(draft.document().text(), text);
        assert!(!draft.can_undo());
    }
}

#[test]
fn given_a_place_deep_inside_when_an_error_names_it_then_it_reads_like_code() {
    assert_eq!(
        path("monitors.0.workspaces.12.name").to_string(),
        "monitors[0].workspaces[12].name"
    );
}

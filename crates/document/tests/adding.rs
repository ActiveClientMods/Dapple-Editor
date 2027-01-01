//! Adding names to objects and elements to lists.

mod support;

use document::EditError;
use serde_json::json;
use support::{after_insert, after_set, draft, insert, path, remove, set};

#[test]
fn given_an_object_over_several_lines_when_a_name_is_added_then_it_looks_like_its_neighbours() {
    assert_eq!(
        after_set("{\r\n\t\"a\": 1\r\n}\r\n", "z", json!(9)),
        "{\r\n\t\"a\": 1,\r\n\t\"z\": 9\r\n}\r\n"
    );
    assert_eq!(
        after_set("{\n    \"a\": 1,\n}", "z", json!({ "k": 1 })),
        "{\n    \"a\": 1,\n    \"z\": {\n        \"k\": 1\n    },\n}"
    );
}

#[test]
fn given_mixed_indentation_when_a_name_is_added_then_it_follows_the_last_neighbour() {
    assert_eq!(
        after_set("{\r\n\t\"a\": 1,\n    \"b\": 2\r\n}", "z", json!(9)),
        "{\r\n\t\"a\": 1,\n    \"b\": 2,\r\n    \"z\": 9\r\n}"
    );
}

#[test]
fn given_an_object_on_one_line_when_a_name_is_added_then_it_stays_on_one_line() {
    let cases = [
        ("{\"a\":1}", "{\"a\":1,\"z\":{\"k\":[1,2]}}"),
        ("{\"a\": 1}", "{\"a\": 1, \"z\": {\"k\": [1, 2]}}"),
        ("{ \"a\": 1 }", "{ \"a\": 1, \"z\": { \"k\": [1, 2] } }"),
        ("{ \"a\": 1, }", "{ \"a\": 1, \"z\": { \"k\": [1, 2] }, }"),
    ];
    for (before, after) in cases {
        assert_eq!(after_set(before, "z", json!({ "k": [1, 2] })), after);
    }
}

#[test]
fn given_comments_when_a_name_is_added_then_they_stay_with_their_values() {
    assert_eq!(
        after_set("{\n  \"a\": 1 // about a\n  // the end\n}", "z", json!(9)),
        "{\n  \"a\": 1, // about a\n  \"z\": 9\n  // the end\n}"
    );
    assert_eq!(
        after_set("{ /* nothing yet */ }", "z", json!(9)),
        "{ \"z\": 9 /* nothing yet */ }"
    );
    assert_eq!(
        after_set("{ // nothing yet\n}", "z", json!(9)),
        "{ // nothing yet\n  \"z\": 9\n}"
    );
}

#[test]
fn given_an_empty_object_when_a_name_is_added_then_it_gets_its_own_line() {
    assert_eq!(after_set("{}", "z", json!(9)), "{\n  \"z\": 9\n}");
    assert_eq!(
        after_set("{\r\n\t\"a\": {}\r\n}", "a.z", json!(9)),
        "{\r\n\t\"a\": {\r\n\t\t\"z\": 9\r\n\t}\r\n}"
    );
}

#[test]
fn given_a_missing_object_when_a_value_in_it_is_set_then_the_object_is_created() {
    assert_eq!(
        after_set("{\n  \"a\": 1\n}", "colours.single", json!("#aabbcc")),
        "{\n  \"a\": 1,\n  \"colours\": {\n    \"single\": \"#aabbcc\"\n  }\n}"
    );
    assert_eq!(
        after_set("{ \"colours\": null }", "colours.single", json!(1)),
        "{ \"colours\": { \"single\": 1 } }"
    );
}

#[test]
fn given_rules_on_one_line_each_when_a_rule_is_added_then_it_gets_one_line_too() {
    let text = "{\n  \"rules\": [\n    { \"id\": \"a\" },\n    { \"id\": \"b\" }\n  ]\n}";
    assert_eq!(
        after_insert(text, "rules.2", json!({ "id": "c", "kind": "Exe" })),
        "{\n  \"rules\": [\n    { \"id\": \"a\" },\n    { \"id\": \"b\" },\n    { \"id\": \"c\", \"kind\": \"Exe\" }\n  ]\n}"
    );
    assert_eq!(
        after_insert(text, "rules.0", json!({ "id": "c" })),
        "{\n  \"rules\": [\n    { \"id\": \"c\" },\n    { \"id\": \"a\" },\n    { \"id\": \"b\" }\n  ]\n}"
    );
}

#[test]
fn given_a_list_on_one_line_when_elements_are_added_then_it_stays_on_one_line() {
    assert_eq!(after_insert("[1, 2]", "0", json!(9)), "[9, 1, 2]");
    assert_eq!(after_insert("[ 1, 2 ]", "0", json!(9)), "[ 9, 1, 2 ]");
    assert_eq!(after_insert("[1, 2]", "1", json!(9)), "[1, 9, 2]");
    assert_eq!(after_insert("[1, 2]", "2", json!(9)), "[1, 2, 9]");
    assert_eq!(after_insert("[]", "0", json!(9)), "[9]");
}

#[test]
fn given_commas_at_the_start_of_lines_when_elements_are_added_then_the_text_stays_valid() {
    assert_eq!(
        after_insert("[\n    1\n  , 2\n]", "1", json!(9)),
        "[\n    1\n  , 9, 2\n]"
    );
}

#[test]
fn given_a_position_behind_the_end_when_an_element_is_added_there_then_nothing_changes() {
    let mut draft = draft("{ \"a\": [1] }");
    for place in ["a.2", "a", "b.0", ""] {
        let error = insert(&mut draft, place, json!(9)).unwrap_err();
        assert_eq!(error, EditError::NoSuchPlace { path: path(place) });
    }
    assert!(!draft.is_changed());
}

#[test]
fn given_a_rule_that_was_added_again_when_another_one_changes_then_its_comment_stays() {
    let mut draft = draft(r#"[{ "id": "a" }, { "kind": "Exe", "id": "b" /* why */ }]"#);
    remove(&mut draft, "1").unwrap();
    insert(&mut draft, "1", json!({ "id": "b", "kind": "Exe" })).unwrap();
    set(&mut draft, "0.id", json!("z")).unwrap();
    assert_eq!(
        draft.document().text(),
        r#"[{ "id": "z" }, { "kind": "Exe", "id": "b" /* why */ }]"#
    );
}

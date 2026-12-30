//! Reading a file changes nothing, and a file that can't be read says why.

mod support;

use document::{Document, DocumentError, ValuePath};
use serde_json::json;

/// Texts that are written in unusual ways.
const UNUSUAL_TEXTS: [&str; 13] = [
    "{}",
    "{\n\t\"a\": 1\n}\n",
    "{\r\n\t\"a\": 1,\r\n    \"b\": 2\r\n}",
    "{\r\n  \"a\": 1,\n  \"b\": 2\r}",
    "{\"a\":1,\"b\":[1,2]}",
    "\u{feff}{ \"a\": 1 }\n",
    "// first\n{ /* second */ \"a\": 1 // third\n}\n// last",
    "{ \"a\": [1, 2,], }",
    "{ \"a\": 1, \"a\": 2 }",
    "{ \"a\": 0.50, \"b\": 1e3, \"c\": -0, \"d\": 1.0 }",
    "{ \"a\": \"\\u00e4\\/\\\"\\\\\", \"\\u0062\": \"\u{e4}\u{1f600}\" }",
    "\n\n  {\n\n\n  \"a\"  :  1  \n\n}  \n\n",
    "[]",
];

#[test]
fn given_an_unusual_text_when_it_is_opened_then_its_bytes_stay_the_same() {
    for text in UNUSUAL_TEXTS {
        let document = Document::from_bytes(text.as_bytes()).unwrap();
        assert_eq!(document.to_bytes(), text.as_bytes(), "{text:?}");
        assert!(!support::draft(text).is_changed());
    }
}

#[test]
fn given_a_byte_order_mark_when_a_value_changes_then_the_mark_stays() {
    let mut draft = support::draft("\u{feff}{\"a\":1}");
    support::set(&mut draft, "a", json!(2)).unwrap();
    assert!(draft.document().has_byte_order_mark());
    assert_eq!(draft.document().to_bytes(), "\u{feff}{\"a\":2}".as_bytes());
}

#[test]
fn given_a_name_that_occurs_twice_when_it_is_read_then_the_last_value_counts() {
    let document = Document::from_bytes(br#"{ "a": 1, "b": 2, "a": 3 }"#).unwrap();
    assert_eq!(document.value(), json!({ "a": 3, "b": 2 }));
}

#[test]
fn given_bytes_that_are_not_utf_8_when_they_are_opened_then_the_error_names_the_line() {
    let error = Document::from_bytes(b"{\n  \"a\": \"\xff\"\n}").unwrap_err();
    assert_eq!(error, DocumentError::NotUtf8 { line: 2 });
}

#[test]
fn given_an_empty_file_when_it_is_opened_then_the_error_says_so() {
    for text in ["", "\n", "// only a comment", "\u{feff}"] {
        let error = Document::from_bytes(text.as_bytes()).unwrap_err();
        assert_eq!(error, DocumentError::Empty, "{text:?}");
    }
    assert!(
        DocumentError::Empty
            .to_string()
            .contains("at least {} into it")
    );
}

#[test]
fn given_a_mistake_when_the_file_is_opened_then_the_error_names_line_and_column() {
    let error = Document::from_bytes(b"{\n  \"a\": 1\n  \"b\": 2\n}").unwrap_err();
    let DocumentError::Syntax { line, column, .. } = error else {
        panic!("{error:?}");
    };
    assert!(line == 2 || line == 3, "line {line}, column {column}");
}

#[test]
fn given_an_extension_of_json_that_komorebi_does_not_read_when_it_is_opened_then_it_is_refused() {
    let texts = [
        "{ a: 1 }",
        "{ 'a': 1 }",
        "{ \"a\": 1 \"b\": 2 }",
        "{ \"a\": 0xff }",
        "{ \"a\": +1 }",
        "{ \"a\": .5 }",
        "{ \"a\": NaN }",
        "{ \"a\": \"\\x41\" }",
        "{ \"a\": 1",
        "{} {}",
    ];
    for text in texts {
        let error = Document::from_bytes(text.as_bytes()).unwrap_err();
        assert!(
            matches!(error, DocumentError::Syntax { .. }),
            "{text}: {error:?}"
        );
    }
}

#[test]
fn given_a_number_that_is_too_large_when_the_file_is_opened_then_the_error_names_the_line() {
    let error = Document::from_bytes(b"{\n\n  \"a\": 1e999\n}").unwrap_err();
    assert_eq!(error, DocumentError::NumberTooLarge { line: 3 });
}

#[test]
fn given_a_text_when_the_line_of_a_value_is_asked_for_then_it_is_that_of_its_name() {
    let text = "// first\n{\n  \"a\":\n    [1,\n    { \"b\": 2 }],\n  \"c\": 3,\n  \"c\": 4\n}";
    let document = Document::from_bytes(text.as_bytes()).unwrap();
    for (path, line) in [
        (vec![], 2),
        (vec!["a".into()], 3),
        (vec!["a".into(), 0.into()], 4),
        (vec!["a".into(), 1.into(), "b".into()], 5),
        // The last one counts
        (vec!["c".into()], 7),
        // Not there, so it is where it is missing
        (vec!["a".into(), 1.into(), "x".into()], 5),
        (vec!["x".into(), "y".into()], 2),
    ] {
        let path = ValuePath::new(path);
        assert_eq!(document.line_of(&path), line, "{path}");
    }
}

/// A file that somebody made to break the app.
mod given_a_file_with_very_deep_values {
    use super::*;

    #[test]
    fn when_it_is_opened_then_it_is_refused_with_the_line() {
        for (open, close) in [("{\"a\":", "}"), ("[", "]")] {
            let text = format!("\n{}1{}", open.repeat(500), close.repeat(500));
            let error = Document::from_bytes(text.as_bytes()).unwrap_err();
            assert_eq!(error.line(), Some(2), "{error}");
        }
    }
}

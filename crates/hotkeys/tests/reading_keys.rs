//! Tests how combinations of keys are read and written.

use hotkeys::{Keys, KeysError};

/// How people read keys from a script.
fn shown(written: &str) -> Option<String> {
    Keys::from_script(written).map(|keys| keys.text())
}

/// What a script gets for something typed.
fn typed(text: &str) -> Result<String, KeysError> {
    Keys::from_typed(text).map(|keys| keys.to_script())
}

/// Keys in a script.
mod given_keys_in_a_script {
    use super::*;

    #[test]
    fn when_they_are_shown_then_each_has_its_usual_name() {
        let cases = [
            ("!h", "Alt + H"),
            ("+!h", "Alt + Shift + H"),
            ("^#PgUp", "Ctrl + Win + Page Up"),
            ("<!Space", "Left Alt + Space"),
            ("<^>!q", "Alt Gr + Q"),
            ("CapsLock & j", "Caps Lock & J"),
            ("!+", "Alt + +"),
            ("!`;", "Alt + ;"),
            ("~*F5", "F5"),
            ("!a up", "Alt + A"),
            ("vk1B", "vk1B"),
            ("ö", "Ö"),
            ("ß", "ß"),
        ];
        for (written, expected) in cases {
            assert_eq!(shown(written).as_deref(), Some(expected), "{written}");
        }
    }

    #[test]
    fn when_they_are_written_again_then_nothing_differs() {
        for written in [
            "!h",
            "+!H",
            "^#pgup",
            "<^>!q",
            "~*F5",
            "$!a up",
            "CapsLock & j",
            "~a & b",
            "!`;",
            "Escape",
            "LControl",
        ] {
            let keys = Keys::from_script(written).unwrap();
            assert_eq!(keys.to_script(), written);
        }
    }

    #[test]
    fn when_a_text_only_looks_like_keys_then_it_is_none() {
        for text in [
            "",
            "!",
            "!foo",
            "x := \"a",
            "MsgBox(\"",
            "! a",
            "<h",
            "F25",
            "F05",
            "vkXY",
        ] {
            let expected = if text == "!" { Some("!") } else { None };
            assert_eq!(shown(text).as_deref(), expected, "{text}");
        }
    }

    #[test]
    fn when_two_mean_the_same_then_they_are_the_same() {
        let is_same = |one: &str, other: &str| {
            Keys::from_script(one)
                .unwrap()
                .is_same_as(&Keys::from_script(other).unwrap())
        };
        for (one, other) in [
            ("!+h", "+!H"),
            ("~!a", "!a"),
            ("Esc", "Escape"),
            ("Del", "delete"),
        ] {
            assert!(is_same(one, other), "{one} {other}");
        }
        for (one, other) in [("!a", "<!a"), ("*!a", "!a"), ("!a up", "!a"), ("!a", "^a")] {
            assert!(!is_same(one, other), "{one} {other}");
        }
    }

    #[test]
    fn when_a_letter_is_alone_then_nobody_can_write_it_any_more() {
        let takes = |written: &str| Keys::from_script(written).unwrap().takes_a_character();
        assert!(takes("h") && takes("+h") && takes("Space"));
        assert!(!takes("!h") && !takes("F5") && !takes("~h") && !takes("a & b"));
    }
}

/// Something that somebody types.
mod given_typed_keys {
    use super::*;

    #[test]
    fn when_they_are_words_then_the_script_gets_signs() {
        let cases = [
            ("Alt + H", "!h"),
            ("shift+alt+h", "!+h"),
            ("Ctrl + Win + Page Up", "^#PgUp"),
            ("strg + entf", ""),
            ("Left Alt + Space", "<!Space"),
            ("Alt Gr + Q", "<^>!q"),
            ("Caps Lock & J", "CapsLock & j"),
            ("Alt + +", "!+"),
            ("Alt++", "!+"),
            ("Alt + Plus", "!+"),
            ("Alt + ;", "!`;"),
            ("Alt + -", "!-"),
            ("Volume Up", "Volume_Up"),
            ("Alt + return", "!Enter"),
            ("f12", "F12"),
        ];
        for (text, expected) in cases {
            if expected.is_empty() {
                assert_eq!(typed(text), Err(KeysError::Unknown("entf".to_owned())));
            } else {
                assert_eq!(typed(text).as_deref(), Ok(expected), "{text}");
            }
        }
    }

    #[test]
    fn when_they_are_signs_of_a_script_then_they_stay() {
        for text in ["!+h", "~!h", "+h", "+", "!a up"] {
            assert_eq!(typed(text).as_deref(), Ok(text));
        }
    }

    #[test]
    fn when_something_is_missing_or_wrong_then_a_sentence_says_what() {
        assert_eq!(typed("  "), Err(KeysError::Empty));
        assert_eq!(typed("Alt"), Err(KeysError::OnlyHeld));
        assert_eq!(typed("Alt + Shift"), Err(KeysError::OnlyHeld));
        assert_eq!(typed("Alt + Hh"), Err(KeysError::Unknown("Hh".to_owned())));
        assert_eq!(typed("H + J"), Err(KeysError::NotHeld("H".to_owned())));
    }

    #[test]
    fn when_shown_keys_are_typed_again_then_they_are_the_same() {
        for written in [
            "!h",
            "+!h",
            "<^>!q",
            "CapsLock & j",
            "!+",
            "!NumpadAdd",
            "#Volume_Up",
            "XButton1",
            "^!Del",
        ] {
            let keys = Keys::from_script(written).unwrap();
            assert!(
                Keys::from_typed(&keys.text()).unwrap().is_same_as(&keys),
                "{written}"
            );
        }
    }
}

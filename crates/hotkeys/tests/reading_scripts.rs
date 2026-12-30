//! Tests which hotkeys are found in a script.

mod support;

use hotkeys::{OpenError, Script};
use support::{INVENTED, listed, script};

/// The title, the condition and the number of hotkeys of each group.
fn groups(script: &Script) -> Vec<(Option<&str>, Option<&str>, usize)> {
    let one = |group: &'_ hotkeys::Group| group.hotkeys.len();
    script
        .groups()
        .iter()
        .map(|group| {
            (
                group.title.as_deref(),
                group.condition.as_deref(),
                one(group),
            )
        })
        .collect()
}

/// A script as people have it.
mod given_a_usual_script {
    use super::*;

    #[test]
    fn when_it_is_read_then_each_hotkey_is_found_with_its_whole_code() {
        assert_eq!(
            listed(&script(INVENTED)),
            [
                "Alt + Q: > close",
                "Alt + M: > minimize",
                "Alt + O: Reload",
                "Alt + Enter: Run(\"invented-terminal.exe\")",
                "Alt + H: (like next)",
                "Alt + Left: > focus left",
                "Alt + L: > focus right",
                "Alt + R: {\r\n    global isResizing := !isResizing ; { is no bracket here\r\n    ToolTip(isResizing ? \"Resize {on}\" : \"\")\r\n}",
                "H: > resize-axis horizontal decrease",
                "L: > resize-axis horizontal increase",
                "Esc: {\r\n    global isResizing := false\r\n}",
                "F5: SoundBeep(\r\n    750,\r\n    200\r\n)",
            ]
        );
    }

    #[test]
    fn when_it_is_read_then_comments_and_conditions_make_groups() {
        assert_eq!(
            groups(&script(INVENTED)),
            [
                (Some("Windows"), None, 4),
                (Some("Focus"), None, 3),
                (Some("Resize"), None, 1),
                (None, Some("isResizing"), 3),
                (None, None, 1),
            ]
        );
    }

    #[test]
    fn when_a_comment_is_behind_a_hotkey_then_it_is_its_note() {
        let script = script(INVENTED);
        let notes: Vec<_> = script
            .hotkeys()
            .iter()
            .filter_map(|one| one.note.as_deref())
            .collect();
        assert_eq!(notes, ["Starts this script again"]);
    }
}

/// Titles without drawn lines.
mod given_plain_comments {
    use super::*;

    #[test]
    fn when_one_is_above_hotkeys_then_it_is_their_title_up_to_the_next_empty_line() {
        let text = "; Focus windows\n; with the arrows\n!a::Foo()\n!b::Foo()\n\n!c::Foo()\n; Move\n\n!d::Foo()\n";
        let expected = [
            (Some("Focus windows"), None, 2),
            (None, None, 1),
            (Some("Move"), None, 1),
        ];
        assert_eq!(groups(&script(text)), expected);
    }

    #[test]
    fn when_one_is_below_a_drawn_line_then_it_is_a_title_and_others_are_notes() {
        let script = script("; =====\n; Focus\n; =====\n; To the left\n!a::Foo()\n!b::Foo()\n");
        assert_eq!(groups(&script), [(Some("Focus"), None, 2)]);
        assert_eq!(script.hotkeys()[0].note.as_deref(), Some("To the left"));
        assert_eq!(script.hotkeys()[1].note, None);
    }

    #[test]
    fn when_it_is_code_that_is_switched_off_then_it_is_no_title() {
        assert_eq!(
            groups(&script("; !x::Foo()\n!a::Foo()\n")),
            [(None, None, 1)]
        );
    }
}

/// Text that could be taken for a hotkey, or for the end of one.
mod given_text_that_misleads {
    use super::*;

    #[test]
    fn when_a_hotkey_is_in_a_text_or_comment_then_it_is_not_found() {
        for text in [
            "x := \"\n(\n!a::Foo()\n)\"\n",
            "/* !a::Foo()\n!b::Foo()\n",
            "/*\n!a::Foo()\n*/\n",
            "; !a::Foo()\n",
            "F() {\n    x := \"!a::b\"\n}\n",
            "MsgBox(\"a::b\")\n",
            "::btw::by the way\n",
            ":*:a::!b::c\n",
        ] {
            assert_eq!(listed(&script(text)), [""; 0], "{text}");
        }
    }

    #[test]
    fn when_a_comment_ends_in_the_middle_then_hotkeys_after_it_are_found() {
        let found = listed(&script(
            "/*\nfoo\n*/ x := 1\n!a::Foo()\n/* foo */\n!b::Foo()\n",
        ));
        assert_eq!(found, ["Alt + A: Foo()", "Alt + B: Foo()"]);
    }

    #[test]
    fn when_brackets_are_in_texts_then_the_next_hotkey_is_still_found() {
        for code in [
            "Send(\"{\")",
            "Send('(')",
            "Send(\"`\"{\")",
            "Foo() ; {",
            "::x::(",
            "Send \"[\"",
        ] {
            let first = if code.starts_with("::") {
                code.to_owned()
            } else {
                format!("!a::{code}")
            };
            let found = listed(&script(&format!("{first}\n!b::Foo()\n")));
            assert_eq!(
                found.last().map(String::as_str),
                Some("Alt + B: Foo()"),
                "{code}"
            );
        }
    }

    #[test]
    fn when_code_goes_on_in_the_next_line_then_it_belongs_to_the_hotkey() {
        for code in [
            "Foo(1,\n2)",
            "x := 1 +\n2",
            "x := \"a\"\n. \"b\"",
            "x := a\nand b",
            "Send(\"\n(\n!z::x\n)\")",
            "Foo \"a\"\n, \"b\"",
        ] {
            let found = listed(&script(&format!("!a::{code}\n^b::Foo()\n")));
            assert_eq!(
                found,
                [format!("Alt + A: {code}"), "Ctrl + B: Foo()".to_owned()]
            );
        }
    }

    #[test]
    fn when_hotkeys_start_with_signs_then_they_do_not_belong_to_the_code_above() {
        let found = listed(&script(
            "!a::x := 1\n^b::x := 2\n+c::x := 3\n~d::x := 4\n!e::x++\n!f::x := 5\n",
        ));
        assert_eq!(found.len(), 6);
    }

    #[test]
    fn when_a_function_follows_the_keys_then_the_hotkey_says_so() {
        assert_eq!(
            listed(&script("!a::\nFoo(key) {\n}\n")),
            ["Alt + A: (function)"]
        );
    }
}

/// Code that runs komorebic.
mod given_code_that_runs_komorebic {
    use super::*;

    /// What the only hotkey does, after the text of a function.
    fn action(function: &str, code: &str) -> String {
        listed(&script(&format!("{function}\n!a::{code}\n"))).remove(0)
    }

    /// The function that most scripts have.
    const FUNCTION: &str =
        "Komorebic(cmd) {\n    RunWait(format(\"komorebic.exe {}\", cmd), , \"Hide\")\n}";

    #[test]
    fn when_it_is_a_single_command_then_it_is_read_as_one() {
        let short = "k(cmd) => Run(\"komorebic \" cmd, , \"Hide\")";
        let below = "Do(cmd)\n{\n    Run(\"komorebic.exe \" cmd)\n}";
        for (function, code) in [
            (FUNCTION, "Komorebic(\"focus left\")"),
            (FUNCTION, "komorebic 'focus left'"),
            (short, "k(\"focus left\")"),
            (below, "Do(\"focus left\")"),
            ("", "Run(\"komorebic.exe focus left\", , \"Hide\")"),
            ("", "RunWait \"komorebic focus left\""),
        ] {
            assert_eq!(action(function, code), "Alt + A: > focus left", "{code}");
        }
    }

    #[test]
    fn when_it_does_more_than_that_then_it_stays_code() {
        for code in [
            "Komorebic(\"focus \" way)",
            "Komorebic(\"focus left\"), Beep()",
            "Run(\"notepad.exe\")",
            "Other(\"focus left\")",
        ] {
            assert_eq!(action(FUNCTION, code), format!("Alt + A: {code}"));
        }
    }
}

/// Files that Dapple can't edit.
mod given_another_kind_of_file {
    use super::*;

    #[test]
    fn when_it_is_for_version_1_then_the_line_that_says_so_is_named() {
        let opened = Script::from_bytes(b"; Old\n#NoEnv\n!a::\nRun, notepad\nreturn\n");
        assert_eq!(opened, Err(OpenError::Old { line: 2 }));
    }

    #[test]
    fn when_it_is_not_utf_8_then_the_line_is_named() {
        let opened = Script::from_bytes(b"!a::Foo()\n!\xf6::Foo()\n");
        assert_eq!(opened, Err(OpenError::NotUtf8 { line: 2 }));
    }

    #[test]
    fn when_it_has_a_mark_at_its_start_then_the_first_hotkey_is_found() {
        assert_eq!(listed(&script("\u{feff}!a::Foo()\n")), ["Alt + A: Foo()"]);
    }
}

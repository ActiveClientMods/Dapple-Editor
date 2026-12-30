//! Tests that a change in a file for `whkd` touches only the hotkey it is about.

mod support;

use hotkeys::{EditError, NewAction};
use support::whkd::{INVENTED, add, correct, remove, set_action, set_keys};
use support::{code, command};

/// Does something else for each program.
fn per_program(text: &str) -> NewAction {
    NewAction::PerProgram(text.to_owned())
}

/// Other keys.
mod given_other_keys {
    use super::*;

    #[test]
    fn when_a_hotkey_gets_them_then_only_they_are_different_and_the_signs_stay_below_each_other() {
        let changed = set_keys(INVENTED, "alt + h", "Alt + Shift + Left").unwrap();
        let (old, new) = (
            "alt + h               : komorebic focus left",
            "alt + shift + left    : komorebic focus left",
        );
        assert_eq!(changed, INVENTED.replace(old, new));
    }

    #[test]
    fn when_the_new_ones_are_too_long_then_a_space_stays() {
        let changed = set_keys(INVENTED, "alt + h", "Ctrl + Alt + Shift + Page Up").unwrap();
        assert!(changed.contains("\nctrl + alt + shift + prior : komorebic focus left\n"));
    }

    #[test]
    fn when_the_file_has_no_columns_then_none_are_made() {
        for (text, expected) in [
            ("alt+h:a\n", "f9:a\n"),
            ("alt + h : a\n", "f9 : a\n"),
            ("  alt + h\t:\ta\n", "  f9\t:\ta\n"),
            ("alt + h [\n a : b\n]\n", "f9 [\n a : b\n]\n"),
            ("alt + h\n[\n a : b\n]\n", "f9\n[\n a : b\n]\n"),
        ] {
            let old = text
                .trim_start()
                .split([':', '[', '\n'])
                .next()
                .unwrap()
                .trim();
            let changed = set_keys(&format!(".shell cmd\n{text}"), old, "F9").unwrap();
            assert_eq!(changed, format!(".shell cmd\n{expected}"));
        }
    }

    #[test]
    fn when_they_are_the_same_in_other_words_then_nothing_changes() {
        let text = ".shell cmd\nCONTROL + vk_return : a\n";
        assert_eq!(
            set_keys(text, "CONTROL + vk_return", "Ctrl+Enter").unwrap(),
            text
        );
    }

    #[test]
    fn when_they_are_taken_then_the_file_stays() {
        let taken = |keys: &str| Err(EditError::Taken(keys.to_owned()));
        assert_eq!(set_keys(INVENTED, "alt + h", "Alt + L"), taken("Alt + L"));
        // These switch all hotkeys off
        assert_eq!(
            set_keys(INVENTED, "alt + h", "Ctrl + Alt + P"),
            taken("Ctrl + Alt + P")
        );
    }

    #[test]
    fn when_whkd_has_no_such_key_then_the_sentence_names_it() {
        for (keys, name) in [
            ("Alt + Wheel up", "Wheel up"),
            ("Alt + Numpad Enter", "Numpad Enter"),
            ("Alt + ß", "ß"),
            ("~!h", "~!h"),
        ] {
            let error = set_keys(INVENTED, "alt + h", keys).unwrap_err().to_string();
            assert!(
                error.contains(&format!("whkd doesn't know \"{name}\"")),
                "{error}"
            );
        }
    }
}

/// Something else to do.
mod given_another_action {
    use super::*;

    #[test]
    fn when_a_command_changes_then_the_comment_behind_it_stays() {
        let changed = set_action(INVENTED, "alt + l", command("focus down")).unwrap();
        assert_eq!(changed, INVENTED.replace("focus right #", "focus down #"));
    }

    #[test]
    fn when_a_command_becomes_code_then_it_stands_in_its_place() {
        let changed = set_action(INVENTED, "alt + q", code(" notepad.exe C:\\a:b \n")).unwrap();
        assert_eq!(
            changed,
            INVENTED.replace("komorebic close", "notepad.exe C:\\a:b")
        );
    }

    #[test]
    fn when_it_differs_in_each_program_then_the_lines_get_brackets_and_lose_them_again() {
        let text = ".shell cmd\r\n  alt + h : komorebic close # x\r\nf9 : a\r\n";
        let lines = per_program("Default : komorebic close\n\n  notepad: Ignore\n");
        let block = ".shell cmd\r\n  alt + h [\r\n      Default : komorebic close\r\n\r\n      notepad: Ignore\r\n  ] # x\r\nf9 : a\r\n";
        assert_eq!(set_action(text, "alt + h", lines).unwrap(), block);
        assert_eq!(
            set_action(block, "alt + h", command("close")).unwrap(),
            text
        );
    }

    #[test]
    fn when_one_program_changes_then_the_rest_of_the_file_stays() {
        let lines = per_program("Default       : komorebic toggle-float\nInvented Game : dir");
        let changed = set_action(INVENTED, "alt + n", lines).unwrap();
        assert_eq!(changed, INVENTED.replace(": Ignore", ": dir"));
    }

    #[test]
    fn when_it_differs_in_each_program_then_it_moves_above_all_others() {
        let start = ".shell cmd\n\n# T\na : x\n";
        for (rest, moved) in [("b : y # n\nc : z\n", "c : z\n"), ("b : y # n", "")] {
            // Without a line ending at the end, there is none afterwards either
            let is_last = moved.is_empty();
            let start_after = if is_last { start.trim_end() } else { start };
            let start_after = start_after.replace(".shell cmd\n", "");
            let block = "b [\n    p : q\n] # n\n";
            assert_eq!(
                set_action(&format!("{start}{rest}"), "b", per_program("p : q")).unwrap(),
                format!(".shell cmd\n{block}{start_after}{moved}")
            );
        }
    }

    #[test]
    fn when_it_is_the_same_in_all_programs_again_then_it_moves_below_the_others_of_its_kind() {
        let (a, b, c) = ("a [\n p : q\n]\n", "b [\n p : q\n]\n", "c : x\n");
        let changed = |text: &str, keys: &str| set_action(text, keys, code("y")).unwrap();
        assert_eq!(
            changed(&format!(".shell cmd\n{a}\n{b}{c}"), "a"),
            format!(".shell cmd\n\n{b}a : y\n{c}")
        );
        assert_eq!(
            changed(&format!(".shell cmd\n{a}{b}{c}"), "b"),
            format!(".shell cmd\n{a}b : y\n{c}")
        );
        assert_eq!(
            changed(&format!(".shell cmd\n{a}{}", b.trim_end()), "a"),
            format!(".shell cmd\n{b}a : y")
        );
    }

    #[test]
    fn when_whkd_would_not_understand_it_then_the_sentence_says_why() {
        for (action, expected) in [
            (code(""), EditError::NoAction),
            (command("  "), EditError::NoAction),
            (code("a\nb"), EditError::OneLine),
            (command("a\nb"), EditError::SeveralLines),
            (code("a # b"), EditError::CommentSign),
        ] {
            assert_eq!(set_action(INVENTED, "alt + h", action), Err(expected));
        }
        for text in ["", "# a", "a-b : c", "a", "a :", ": b", "[ : b", "a : b\n]"] {
            let error = set_action(INVENTED, "alt + h", per_program(text));
            assert!(matches!(error, Err(EditError::Whkd(_))), "{text}");
        }
    }
}

/// Commands after which a shell waits for more.
mod given_something_that_stays_open {
    use super::*;

    #[test]
    fn when_powershell_would_wait_for_the_rest_then_it_is_refused() {
        for text in ["a 'b", "a \"b", "a \"b`\"", "a { b", "a (b", "a |", "a `"] {
            for action in [code(text), per_program(&format!("a : {text}"))] {
                assert_eq!(
                    set_action(INVENTED, "alt + h", action),
                    Err(EditError::Open),
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn when_all_is_closed_or_another_shell_runs_it_then_it_is_used() {
        for text in [
            "a '\"' \"it's\"",
            "if (a) { b[1] }",
            "a `' b",
            "a 'it''s (' | b",
        ] {
            set_action(INVENTED, "alt + h", code(text)).expect(text);
        }
        set_action(".shell cmd\nalt + h : a", "alt + h", code("a 'b")).unwrap();
    }
}

/// Hotkeys that come and go.
mod given_more_or_fewer_hotkeys {
    use super::*;

    #[test]
    fn when_one_is_removed_then_its_lines_are_gone() {
        assert_eq!(
            remove(INVENTED, "alt + m").unwrap(),
            INVENTED.replace("alt + m               : komorebic minimize\n", "")
        );
        assert_eq!(
            remove(INVENTED, "alt + n").unwrap(),
            INVENTED.replace(
                "alt + n [\n    Default       : komorebic toggle-float\n    Invented Game : Ignore\n]\n",
                ""
            )
        );
    }

    #[test]
    fn when_the_last_one_is_removed_then_it_stays_as_whkd_needs_one() {
        assert_eq!(
            remove(".shell cmd\nalt + h : a", "alt + h"),
            Err(EditError::LastOne)
        );
    }

    #[test]
    fn when_one_is_added_then_it_looks_like_the_one_before_it() {
        let added = add(INVENTED, Some("alt + m"), "Alt+Shift+X", command("stop")).unwrap();
        let line = "alt + m               : komorebic minimize\n";
        assert_eq!(
            added,
            INVENTED.replace(
                line,
                &format!("{line}alt + shift + x       : komorebic stop\n")
            )
        );
    }

    #[test]
    fn when_one_is_added_without_a_place_then_it_comes_last() {
        for (text, expected) in [
            (".shell cmd", ".shell cmd\r\nf9 : a"),
            (".shell cmd\nalt + h : b", ".shell cmd\nalt + h : b\nf9 : a"),
            (
                ".shell cmd\nalt + h : b\n",
                ".shell cmd\nalt + h : b\nf9 : a\n",
            ),
        ] {
            assert_eq!(add(text, None, "F9", code("a")).unwrap(), expected);
        }
    }

    #[test]
    fn when_one_is_added_that_differs_in_each_program_then_it_has_brackets() {
        let added = add(".shell cmd\n", None, "F9", per_program("a : b")).unwrap();
        assert_eq!(added, ".shell cmd\nf9 [\n    a : b\n]\n");
    }

    #[test]
    fn when_it_is_added_after_one_of_the_other_kind_then_it_goes_to_its_own_kind() {
        let block = "alt + n [\n    Default       : komorebic toggle-float\n    Invented Game : Ignore\n]\n";
        for after in [None, Some("alt + n"), Some("alt + h")] {
            assert_eq!(
                add(INVENTED, after, "F8", per_program("a : b")).unwrap(),
                INVENTED.replace(block, &format!("{block}f8 [\n    a : b\n]\n")),
            );
        }
        let two = format!(".shell cmd\n{block}f1 [\n a : b\n]\nf2 : c\n");
        assert_eq!(
            add(&two, Some("alt + n"), "F8", code("x")).unwrap(),
            two.replace("f2", "f8 : x\nf2")
        );
        assert_eq!(
            add(".shell cmd\n\nf1 : a", None, "F8", per_program("a : b")).unwrap(),
            ".shell cmd\nf8 [\n    a : b\n]\n\nf1 : a"
        );
    }
}

/// Lines that `whkd` can't read.
mod given_a_broken_line {
    use super::*;

    /// A file with one of them between hotkeys.
    const TEXT: &str = ".shell powershell\r\nf1 : a\r\n  h / left  : b\r\nf2 : c\r\n";

    #[test]
    fn when_it_is_corrected_then_only_it_changes() {
        for (new, expected) in [
            ("h : b", "  h : b\r\n"),
            (" h : b\nleft : b\n", "  h : b\r\nleft : b\r\n"),
            ("# off", "  # off\r\n"),
            (" ", ""),
        ] {
            assert_eq!(
                correct(TEXT, new).unwrap(),
                TEXT.replace("  h / left  : b\r\n", expected),
                "{new}"
            );
        }
    }

    #[test]
    fn when_the_new_text_is_not_possible_then_nothing_changes() {
        for (new, part) in [
            ("h / j : b", "no \"/\""),
            ("h : b\nalt", "\":\" and a command"),
            (".pause f5", "here"),
            ("f2 : b", "belongs to another"),
            ("h : 'b", "isn't closed"),
            ("h : a\nj [\n a : b\n]", "above all others"),
        ] {
            let error = correct(TEXT, new).unwrap_err().to_string();
            assert!(error.contains(part), "{new}: {error}");
        }
    }

    #[test]
    fn when_whkd_would_not_read_it_in_that_place_then_it_moves() {
        let block = "f3 [\n a : b\n]";
        let text = format!(".shell cmd\nf1 : a\n{block}\nf2 : c");
        assert_eq!(
            correct(&text, block).unwrap(),
            format!(".shell cmd\n{block}\nf1 : a\nf2 : c")
        );
        let text = format!(".shell cmd\nh / j : d\n{block}\nf2 : c");
        assert_eq!(
            correct(&text, "h : d").unwrap(),
            format!(".shell cmd\n{block}\nh : d\nf2 : c")
        );
    }

    #[test]
    fn when_another_hotkey_changes_then_it_stays() {
        assert_eq!(
            set_keys(TEXT, "f2", "F5").unwrap(),
            TEXT.replace("f2", "f5")
        );
        assert_eq!(remove(TEXT, "f1").unwrap(), TEXT.replace("f1 : a\r\n", ""));
    }
}

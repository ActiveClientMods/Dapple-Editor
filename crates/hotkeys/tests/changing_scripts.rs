//! Tests that a change touches only the hotkey it is about.

mod support;

use hotkeys::EditError;
use support::{INVENTED, add, code, command, remove, script, set_action, set_keys};

/// Other keys.
mod given_other_keys {
    use super::*;

    #[test]
    fn when_a_hotkey_gets_them_then_only_they_are_different() {
        let changed = set_keys(INVENTED, "!o", "Ctrl + Alt + R").unwrap();
        assert_eq!(changed, INVENTED.replace("!o:: Reload ;", "^!r:: Reload ;"));
    }

    #[test]
    fn when_the_old_ones_listened_in_a_special_way_then_the_new_ones_do_too() {
        assert_eq!(
            set_keys("~*F5::Foo()", "~*F5", "F6").unwrap(),
            "~*F6::Foo()"
        );
        assert_eq!(
            set_keys("!a up::Foo()", "!a up", "Alt + B").unwrap(),
            "!b up::Foo()"
        );
    }

    #[test]
    fn when_they_are_the_old_ones_in_another_order_then_nothing_is_different() {
        let text = "+!H::Foo()";
        assert_eq!(set_keys(text, "+!H", "Alt + Shift + H").unwrap(), text);
    }

    #[test]
    fn when_another_hotkey_has_them_then_nothing_changes() {
        let taken = Err(EditError::Taken("Alt + M".to_owned()));
        assert_eq!(set_keys(INVENTED, "!q", "Alt + M"), taken);
    }

    #[test]
    fn when_a_hotkey_with_another_condition_has_them_then_that_is_fine() {
        assert!(set_keys(INVENTED, "!q", "H").is_ok());
    }

    #[test]
    fn when_a_script_can_not_say_them_then_nothing_changes() {
        assert_eq!(
            set_keys("!a::Foo()", "!a", ":"),
            Err(EditError::ChangesMore)
        );
    }
}

/// Something else to do.
mod given_another_action {
    use super::*;

    #[test]
    fn when_a_command_follows_a_command_then_only_its_words_are_different() {
        let changed = set_action(INVENTED, "!q", command("focus up")).unwrap();
        assert_eq!(
            changed,
            INVENTED.replace("Komorebic(\"close\")", "Komorebic(\"focus up\")")
        );
        let changed = set_action(
            "!a::Run('komorebic focus left', , 'Hide') ; x",
            "!a",
            command("komorebic.exe stop"),
        );
        assert_eq!(changed.unwrap(), "!a::Run('komorebic stop', , 'Hide') ; x");
    }

    #[test]
    fn when_a_command_follows_other_code_then_the_function_of_the_script_is_used() {
        let changed = set_action(INVENTED, "!o", command("retile")).unwrap();
        assert_eq!(
            changed,
            INVENTED.replace("Reload ;", "Komorebic(\"retile\") ;")
        );
    }

    #[test]
    fn when_the_script_has_no_function_then_the_program_is_run() {
        let changed = set_action("!a::Foo()", "!a", command("rename \"a ;b\"")).unwrap();
        assert_eq!(
            changed,
            "!a::Run(\"komorebic.exe rename `\"a `;b`\"\", , \"Hide\")"
        );
        assert_eq!(
            support::listed(&script(&changed)),
            ["Alt + A: > rename \"a ;b\""]
        );
    }

    #[test]
    fn when_code_has_several_lines_then_it_gets_brackets_and_the_line_endings_of_the_file() {
        let changed = set_action(
            "!a:: Foo() ; x\r\n!b::Foo()\r\n",
            "!a",
            code("One()\n\nTwo()"),
        )
        .unwrap();
        assert_eq!(
            changed,
            "!a:: {\r\n    One()\r\n\r\n    Two()\r\n} ; x\r\n!b::Foo()\r\n"
        );
    }

    #[test]
    fn when_a_block_starts_in_its_own_line_then_one_line_moves_up_to_the_keys() {
        let changed =
            set_action("!a::\n{\n    Foo()\n}\n!b::Foo()\n", "!a", code("Bar()")).unwrap();
        assert_eq!(changed, "!a:: Bar()\n!b::Foo()\n");
    }

    #[test]
    fn when_a_hotkey_shares_its_code_then_the_other_one_keeps_it() {
        let changed = set_action(INVENTED, "!h", command("cycle-focus previous")).unwrap();
        assert_eq!(
            changed,
            INVENTED.replace("!h::", "!h:: Komorebic(\"cycle-focus previous\")")
        );
    }

    #[test]
    fn when_a_bracket_or_quote_is_missing_then_nothing_changes() {
        for wrong in ["Foo(", "{\nFoo()", "Foo(\"a ;b\")", "Foo() }\n{"] {
            let changed = set_action("!a::Foo()\n!b::Foo()\n", "!a", code(wrong));
            assert_eq!(changed, Err(EditError::ChangesMore), "{wrong}");
        }
    }

    #[test]
    fn when_there_is_none_then_nothing_changes() {
        assert_eq!(
            set_action("!a::Foo()", "!a", code(" ")),
            Err(EditError::NoAction)
        );
        assert_eq!(
            set_action("!a::Foo()", "!a", command("komorebic ")),
            Err(EditError::NoAction)
        );
        assert_eq!(
            set_action("!a::Foo()", "!a", command("a\nb")),
            Err(EditError::SeveralLines)
        );
    }

    #[test]
    fn when_the_code_belongs_to_a_function_or_a_comment_is_in_between_then_nothing_changes() {
        assert_eq!(
            set_action("!a::\nFoo(k) {\n}\n", "!a", code("x")),
            Err(EditError::Function)
        );
        let text = "!a::\n; Why\n{\nFoo()\n}\n";
        assert_eq!(
            set_action(text, "!a", code("x")),
            Err(EditError::CommentBetween)
        );
    }
}

/// A hotkey that nobody needs.
mod given_a_hotkey_to_remove {
    use super::*;

    #[test]
    fn when_it_goes_then_all_of_its_lines_go_and_no_others() {
        assert_eq!(
            remove(INVENTED, "!m").unwrap(),
            INVENTED.replace("!m:: Komorebic(\"minimize\")\r\n", "")
        );
        assert_eq!(
            remove("!a::\n{\nFoo()\n}\n!b::Foo()", "!a").unwrap(),
            "!b::Foo()"
        );
        assert_eq!(
            remove("\u{feff}!a::Foo()\n!b::Foo()", "!a").unwrap(),
            "\u{feff}!b::Foo()"
        );
    }

    #[test]
    fn when_the_one_above_shares_its_code_then_that_one_gets_it() {
        let changed = remove(INVENTED, "!Left").unwrap();
        assert_eq!(changed, INVENTED.replace("!h::\r\n!Left::", "!h::"));
        assert_eq!(
            remove(INVENTED, "!h").unwrap(),
            INVENTED.replace("!h::\r\n", "")
        );
    }
}

/// A new hotkey.
mod given_a_new_hotkey {
    use super::*;

    #[test]
    fn when_it_follows_another_one_then_it_looks_like_it() {
        let changed = add(INVENTED, Some("!m"), "Alt + F", command("toggle-float")).unwrap();
        let line = "!m:: Komorebic(\"minimize\")\r\n";
        assert_eq!(
            changed,
            INVENTED.replace(line, &format!("{line}!f:: Komorebic(\"toggle-float\")\r\n"))
        );
    }

    #[test]
    fn when_it_follows_hotkeys_that_share_their_code_then_it_comes_after_all_of_them() {
        let changed = add(
            "!a::\n!b::Foo()\n!c::Foo()",
            Some("!a"),
            "Alt + D",
            code("Bar()"),
        )
        .unwrap();
        assert_eq!(changed, "!a::\n!b::Foo()\n!d:: Bar()\n!c::Foo()");
    }

    #[test]
    fn when_it_follows_a_function_then_the_function_stays_with_its_keys() {
        let changed = add("!a::\nFoo(k) {\n}\n", Some("!a"), "Alt + D", code("Bar()")).unwrap();
        assert_eq!(changed, "!d:: Bar()\n!a::\nFoo(k) {\n}\n");
    }

    #[test]
    fn when_it_follows_the_last_line_without_an_ending_then_that_line_stays_whole() {
        assert_eq!(
            add("!a::Foo()", Some("!a"), "Alt + B", code("Bar()")).unwrap(),
            "!a::Foo()\r\n!b::Bar()"
        );
    }

    #[test]
    fn when_it_follows_none_then_it_always_works() {
        let text = "x := 1\n#HotIf x\na::Foo()\n";
        assert_eq!(
            add(text, None, "Alt + B", code("Bar()")).unwrap(),
            "x := 1\n!b:: Bar()\n#HotIf x\na::Foo()\n"
        );
        assert_eq!(
            add("", None, "Alt + B", code("Bar()")).unwrap(),
            "!b:: Bar()\r\n"
        );
    }

    #[test]
    fn when_its_keys_are_taken_then_nothing_changes() {
        let taken = Err(EditError::Taken("H".to_owned()));
        assert_eq!(add(INVENTED, Some("l"), "H", code("x")), taken);
        assert!(add(INVENTED, Some("!m"), "H", code("x")).is_ok());
    }
}

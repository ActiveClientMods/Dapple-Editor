//! Tests which hotkeys are found in a file for `whkd`, and what is refused.

mod support;

use hotkeys::{Action, OpenError};
use support::lines_of;
use support::whkd::{INVENTED, layout, read, with_shell};

/// The line and the sentence about what is wrong.
#[allow(
    clippy::expect_used,
    reason = "a file without a mistake should stop the test"
)]
fn mistake(text: &str) -> (usize, String) {
    let error = read(text).expect_err(text);
    (error.line(), error.to_string())
}

/// A usual file.
mod given_an_invented_file {
    use super::*;

    #[test]
    fn when_it_is_read_then_all_hotkeys_are_found_in_their_order() {
        let file = read(INVENTED).unwrap();
        assert_eq!(
            lines_of(file.hotkeys()),
            [
                "Alt + Q: > close",
                "Alt + M: > minimize",
                "Alt + Enter: Start-Process \"invented-terminal.exe\"",
                "Alt + H: > focus left",
                "Alt + L: > focus right",
                "Alt + =: > resize-axis horizontal increase",
                "Alt + Shift + Page Up: komorebic resize-axis vertical increase; komorebic retile",
                "Alt + N: [Default       : komorebic toggle-float\nInvented Game : Ignore]",
                "F9: Get-Date",
            ]
        );
    }

    #[test]
    fn when_it_is_read_then_comments_are_titles_and_notes() {
        let file = read(INVENTED).unwrap();
        let titles: Vec<_> = file
            .groups()
            .iter()
            .map(|group| {
                (
                    group.title.as_deref().unwrap_or("none"),
                    group.hotkeys.len(),
                )
            })
            .collect();
        assert_eq!(
            titles,
            [
                ("Windows", 3),
                ("Focus", 2),
                ("Sizes", 2),
                ("Different in each program", 2)
            ]
        );
        let notes: Vec<_> = file
            .hotkeys()
            .iter()
            .filter_map(|one| one.note.as_deref())
            .collect();
        assert_eq!(notes, ["The other side"]);
    }

    #[test]
    fn when_it_has_windows_line_endings_then_it_means_the_same() {
        let windows = read(&INVENTED.replace('\n', "\r\n")).unwrap();
        assert_eq!(
            lines_of(windows.hotkeys()),
            lines_of(read(INVENTED).unwrap().hotkeys())
        );
    }
}

/// Things that `whkd` accepts.
mod given_unusual_forms {
    use super::*;

    #[test]
    fn when_they_are_read_then_they_mean_what_whkd_does() {
        for (text, expected) in [
            ("alt+h:komorebic close", "Alt + H: > close"),
            (
                "  ALT\t+ SHIFT + H :  Komorebic.exe  close  ",
                "Alt + Shift + H: > close",
            ),
            ("vk_lmenu + vk_oem_1 : a : b [c]", "Left Alt + ;: a : b [c]"),
            (
                "control + rctrl + numpad5 : a",
                "Ctrl + Right Ctrl + Numpad 5: a",
            ),
            ("i + o : a", "I & O: a"),
            ("alt + i + o : a", "Alt + I & O: a"),
            ("vk_lwin : a", "Left Win: a"),
            ("alt + oem_102 : a", "Alt + vkE2: a"),
            ("alt + n\n\n# x\n[\n\ta : b\n]", "Alt + N: [a : b]"),
            (
                "alt + n [\n\n  a b : c # d\n\n  # e\n  f : g\n\n]",
                "Alt + N: [a b : c # d\n\n# e\nf : g]",
            ),
            (
                "alt + n [\n7zip : a\nA1 b_2 : c\n]",
                "Alt + N: [7zip : a\nA1 b_2 : c]",
            ),
            ("alt + h : komorebic", "Alt + H: komorebic"),
            (
                "alt + h : komorebic close > x",
                "Alt + H: komorebic close > x",
            ),
        ] {
            let file = with_shell(text).unwrap();
            assert_eq!(lines_of(file.hotkeys()), [expected], "{text}");
        }
    }

    #[test]
    fn when_there_is_no_hotkey_yet_then_one_can_still_be_added() {
        assert_eq!(read(".shell cmd").unwrap().hotkeys(), []);
        assert_eq!(read("# x\n\n.shell pwsh # y\n").unwrap().hotkeys(), []);
    }

    #[test]
    fn when_a_key_has_a_sign_then_the_keyboard_says_which() {
        let german = hotkeys::KeyLayout::new(|key| (key == 0xBA).then_some('ü'));
        let file = hotkeys::Whkdrc::from_bytes(b".shell cmd\nalt + oem_1 : a", &german).unwrap();
        assert_eq!(lines_of(file.hotkeys()), ["Alt + Ü: a"]);
    }
}

/// Things that `whkd` refuses, or that do nothing.
mod given_a_mistake {
    use super::*;

    #[test]
    fn when_it_is_in_a_line_then_that_line_is_named() {
        let shell = "# a\n.shell cmd\n\n";
        for (rest, line, part) in [
            ("alt + h", 4, "\":\" and a command"),
            ("alt + h komorebic close", 4, "\":\" and a command"),
            ("alt + h :", 4, "no command"),
            ("alt + h : # x", 4, "no command"),
            ("alt + enter : a", 4, "no key \"enter\""),
            ("h / left : a", 4, "no key \"h / left\""),
            ("super + h : a", 4, "no key \"super\""),
            (": a", 4, "no key \"\""),
            ("alt + shift : a", 4, "one other key last"),
            ("h + alt : a", 4, "one other key last"),
            ("h + j + k : a", 4, "one other key last"),
            ("alt + h [ a : b ]", 4, "same line"),
            ("alt + h [\n a : b\n] c", 6, "same line"),
            ("alt + h [\n a : b\n", 4, "is missing"),
            ("alt + h [\n # a : b\n]", 4, "at least one program"),
            ("alt + h [\n a : b\n c\n]", 6, "\"c\" isn't right"),
            ("alt + h [\n a :\n]", 5, "\"a :\" isn't right"),
            ("alt + h [\n a : # b\n]", 5, "\"a : # b\" isn't right"),
            ("alt + h [\n a.exe : b\n]", 5, "\"a.exe\" as the name"),
            ("alt + h [\n a-b : b\n]", 5, "\"a-b\" as the name"),
            ("alt + h [\n Größe : b\n]", 5, "\"Größe\" as the name"),
            ("alt + h [\n 77 : b\n]", 5, "\"77\" as the name"),
            ("alt + h [\n a 2024 : b\n]", 5, "\"a 2024\" as the name"),
            ("alt + h [\n A++ : b\n]", 5, "\"A++\" as the name"),
            (".shell cmd", 4, "doesn't know \".shell cmd\" here"),
            (".pause", 4, "doesn't know \".pause\" here"),
            (".pause_hook a", 4, "doesn't know \".pause_hook a\" here"),
            (".pause alt + esc", 4, "no key \"esc\""),
            (".other a", 4, "doesn't know \".other a\" here"),
            ("komorebic close", 4, "\":\" and a command"),
        ] {
            let (found, sentence) = mistake(&format!("{shell}{rest}"));
            assert_eq!(found, line, "{rest}: {sentence}");
            assert!(sentence.contains(part), "{rest}: {sentence}");
        }
    }

    #[test]
    fn when_the_shell_is_missing_or_wrong_then_that_comes_first() {
        for (text, line, part) in [
            ("", 1, "\".shell powershell\""),
            ("# a\n", 1, "\".shell powershell\""),
            ("# a\nalt + h : b", 2, "\".shell powershell\""),
            (".pause alt + h\n.shell cmd", 1, "\".shell powershell\""),
            (".shell bash", 1, "shell \"bash\""),
            ("\u{feff}.shell cmd", 1, "BOM"),
        ] {
            let (found, sentence) = mistake(text);
            assert_eq!(found, line, "{text}: {sentence}");
            assert!(sentence.contains(part), "{text}: {sentence}");
        }
    }

    #[test]
    fn when_it_is_not_utf_8_then_the_line_is_named() {
        let error = hotkeys::Whkdrc::from_bytes(b".shell cmd\nalt + h : \xFC", &layout());
        assert_eq!(error, Err(OpenError::NotUtf8 { line: 2 }));
    }
}

/// Every key.
mod given_all_names_of_keys {
    use super::*;

    #[test]
    fn when_they_are_read_then_people_can_type_what_they_see() {
        let names = "a z 0 9 f1 f24 return escape space tab back delete insert home end prior next up down left right capital scroll numlock snapshot pause apps help sleep clear select print execute numpad0 numpad9 add subtract multiply divide decimal separator volume_mute volume_up volume_down media_next_track media_prev_track media_stop media_play_pause play zoom browser_back browser_forward browser_refresh browser_stop browser_search browser_favorites browser_home launch_mail launch_media_select launch_app1 launch_app2 oem_1 oem_2 oem_3 oem_4 oem_5 oem_6 oem_7 oem_8 oem_102 oem_plus oem_comma oem_minus oem_period";
        for name in names.split(' ') {
            let text = format!(".shell cmd\nalt + f7 : a\nalt + {name} : b");
            let file = read(&text).unwrap();
            let shown = file.hotkeys()[1].keys.text();
            assert!(matches!(file.hotkeys()[1].action, Action::Code(_)));
            let without = ".shell cmd\nalt + f7 : a\n";
            let again = support::whkd::set_keys(without, "alt + f7", &shown).unwrap();
            assert_eq!(again, format!(".shell cmd\nalt + {name} : a\n"), "{shown}");
        }
    }
}

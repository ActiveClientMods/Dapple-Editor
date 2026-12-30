//! Tests changes that are not saved yet.

mod support;

use hotkeys::{Draft, Edit};
use support::{INVENTED, code, command, id_in, lines_of, script};

/// Gives a hotkey other keys.
#[allow(clippy::unwrap_used, reason = "a refused change should stop the test")]
fn set_keys(draft: &mut Draft, hotkey: &str, keys: &str) {
    let hotkey = id_in(draft.current(), hotkey);
    draft
        .apply(Edit::SetKeys {
            hotkey,
            keys: keys.to_owned(),
        })
        .unwrap();
}

/// A draft with changes.
mod given_changes {
    use super::*;

    #[test]
    fn when_they_are_taken_back_and_brought_back_then_the_text_follows() {
        let mut draft = Draft::new(script(INVENTED));
        set_keys(&mut draft, "!q", "Alt + Z");
        let changed = draft.current().text().to_owned();
        assert!(draft.is_changed() && draft.can_undo() && !draft.can_redo());

        draft.undo();
        assert_eq!(draft.current().text(), INVENTED);
        assert!(!draft.is_changed() && !draft.can_undo() && draft.can_redo());

        draft.redo();
        assert_eq!(draft.current().text(), changed);
    }

    #[test]
    fn when_they_are_counted_then_each_hotkey_counts_once() {
        let mut draft = Draft::new(script(INVENTED));
        set_keys(&mut draft, "!q", "Alt + Z");
        set_keys(&mut draft, "!z", "Alt + Y");
        let hotkey = id_in(draft.current(), "!l");
        draft.apply(Edit::Remove { hotkey }).unwrap();
        let after = Some(id_in(draft.current(), "!r"));
        draft
            .apply(Edit::Add {
                after,
                keys: "F9".to_owned(),
                action: code("Foo()"),
            })
            .unwrap();

        let edited = draft.edited();

        assert_eq!(edited.keys, ["Alt + Y", "Alt + L", "F9"]);
        assert_eq!(edited.positions, [0, 7]);
    }

    #[test]
    fn when_a_change_changes_nothing_then_there_is_nothing_to_take_back() {
        let mut draft = Draft::new(script(INVENTED));
        set_keys(&mut draft, "!q", "Alt + Q");
        assert!(!draft.can_undo());
    }
}

/// A script that somebody else changed in the meantime.
mod given_a_newer_script {
    use super::*;

    #[test]
    fn when_the_changes_are_made_again_then_those_that_do_not_fit_are_named() {
        let mut draft = Draft::new(script("!a::Foo()\n!b::Foo()\n!c::Foo()\n"));
        set_keys(&mut draft, "!a", "Alt + X");
        let hotkey = id_in(draft.current(), "!c");
        draft
            .apply(Edit::SetAction {
                hotkey,
                action: command("stop"),
            })
            .unwrap();

        let (moved, lost) = draft.rebase(script("; New\n!0::Foo()\n!c::Bar()\n"));

        assert_eq!(
            lines_of(moved.current().hotkeys()),
            ["Alt + 0: Foo()", "Alt + C: > stop"]
        );
        assert_eq!(lost, ["Alt + A"]);
        assert!(moved.can_undo());
    }
}

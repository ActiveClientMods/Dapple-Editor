//! Tests with invented files for `whkd` of all kinds that a change never touches another line.

mod support;

use hotkeys::{Edit, HotkeyId, HotkeyText, NewAction};
use proptest::prelude::*;
use support::whkd::read;

/// Lines without a hotkey.
const PIECES: &[&str] = &[
    "\n",
    "# A comment\n",
    "   # --- A title ---\n",
    "# alt + x : off\n",
    "\t\n",
];

/// What follows the keys of a hotkey.
const BODIES: &[&str] = &[
    " : komorebic focus left\n",
    ":dir\n",
    "     : komorebic stop # A note\n",
    "\t:\techo [a:b] | sort   \n",
    " [\n    Default : komorebic close\n    b c : Ignore # x\n]\n",
    "\n\n[ # A note\n# y\na : b\n   ]\n",
];

/// Invents a file. No keys are there twice.
fn any_file() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        prop::sample::select(PIECES).prop_map(|piece| (false, piece)),
        prop::sample::select(BODIES).prop_map(|body| (true, body)),
    ];
    (prop::collection::vec(piece, 0..14), any::<bool>()).prop_map(|(pieces, is_windows)| {
        let mut text = "# First\n.shell cmd\n".to_owned();
        for (index, (is_hotkey, piece)) in pieces.into_iter().enumerate() {
            if is_hotkey {
                text.push_str(&format!("  Alt + F{}", index + 1));
            }
            text.push_str(piece);
        }
        if is_windows {
            text.replace('\n', "\r\n")
        } else {
            text
        }
    })
}

/// Invents a change for a file.
fn edit(file: &HotkeyText, kind: u8, which: prop::sample::Index) -> Edit {
    let count = file.hotkeys().len();
    let hotkey = (count > 0).then(|| {
        let index = which.index(count);
        HotkeyId {
            index,
            keys: file.keys_as_written(&file.hotkeys()[index]).to_owned(),
        }
    });
    let keys = "Ctrl + J".to_owned();
    let lines = NewAction::PerProgram("a : b\n\nc : d".to_owned());
    match (kind, hotkey) {
        (0, Some(hotkey)) => Edit::SetKeys { hotkey, keys },
        (1, Some(hotkey)) => Edit::SetAction {
            hotkey,
            action: lines,
        },
        (2, Some(hotkey)) => Edit::SetAction {
            hotkey,
            action: NewAction::Command("focus right".to_owned()),
        },
        (3, Some(hotkey)) => Edit::Remove { hotkey },
        (4, after) => Edit::Add {
            after,
            keys,
            action: lines,
        },
        (_, after) => Edit::Add {
            after,
            keys,
            action: NewAction::Code("dir".to_owned()),
        },
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 3000, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn given_any_file_when_a_hotkey_changes_then_all_lines_around_it_stay(
        text in any_file(),
        kind in 0_u8..6,
        which in any::<prop::sample::Index>(),
    ) {
        let file = HotkeyText::from(read(&text).unwrap());
        let edit = edit(&file, kind, which);
        let Ok(changed) = file.apply(&edit) else {
            // Only the last hotkey can't be removed
            let is_last = matches!(edit, Edit::Remove { .. }) && file.hotkeys().len() == 1;
            prop_assert!(is_last);
            return Ok(());
        };

        // Both texts are equal before and after one place, and there is only one hotkey in it
        let (old, new): (Vec<_>, Vec<_>) = (text.lines().collect(), changed.text().lines().collect());
        let before = old.iter().zip(&new).take_while(|(one, other)| one == other).count();
        let after = old[before..].iter().rev().zip(new[before..].iter().rev())
            .take_while(|(one, other)| one == other).count();
        let gone = &old[before..old.len() - after];
        prop_assert!(gone.iter().filter(|line| line.contains("Alt + F")).count() <= 1);

        let (all, windows) = (changed.text().matches('\n').count(), changed.text().matches("\r\n").count());
        prop_assert_eq!(windows, if text.contains("\r\n") { all } else { 0 });
        if let Edit::Add { .. } = edit {
            prop_assert_eq!(changed.hotkeys().len(), file.hotkeys().len() + 1);
        }
    }
}

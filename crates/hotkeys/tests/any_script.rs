//! Tests with invented scripts of all kinds that a change never touches another hotkey.

use hotkeys::{Edit, HotkeyId, NewAction, Script};
use proptest::prelude::*;

/// Pieces of scripts. Each has whole lines, and some are not even right.
const PIECES: &[&str] = &[
    "\n",
    "; A comment\n",
    "; --- A title ---\n",
    "x := 1\n",
    "#HotIf x\n",
    "#HotIf\n",
    "F(a) {\n    return a ; !z::F(1)\n}\n",
    "K(c) => Run(\"komorebic.exe \" c)\n",
    "/*\n!z::F(1)\n*/\n",
    "::btw::by the way (\n",
    "text := \"\n(\n!z::F(1)\n)\"\n",
    "Send(\"{\")\n",
    "}\n",
    "Broken(\"\n",
];

/// What a hotkey can do in the invented scripts.
const CODES: &[&str] = &[
    "F(1)\n",
    " K(\"focus left\") ; A note\n",
    "Run(\"komorebic.exe stop\", , \"Hide\")\n",
    "{\n    F(1)\n    if x {\n        F(\"}\")\n    }\n}\n",
    "\n{\n    F(1)\n}\n",
    "\n",
    "F(1,\n    2)\n",
];

/// Invents a script. No keys are there twice, as `AutoHotkey` would refuse that.
fn any_script() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        prop::sample::select(PIECES).prop_map(|piece| (None, piece)),
        prop::sample::select(CODES).prop_map(|code| (Some(()), code)),
    ];
    (prop::collection::vec(piece, 0..14), any::<bool>()).prop_map(|(pieces, is_windows)| {
        let mut text = String::new();
        for (index, (hotkey, piece)) in pieces.into_iter().enumerate() {
            if hotkey.is_some() {
                text.push_str(&format!("!F{}::", index + 1));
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

/// Invents a change for a script.
fn edit(script: &Script, kind: u8, which: prop::sample::Index) -> Edit {
    let count = script.hotkeys().len();
    let hotkey = (count > 0).then(|| {
        let index = which.index(count);
        HotkeyId {
            index,
            keys: script.hotkeys()[index].keys.to_script(),
        }
    });
    let action = NewAction::Code("One()\nTwo()".to_owned());
    let command = NewAction::Command("focus right".to_owned());
    match (kind, hotkey) {
        (0, Some(hotkey)) => Edit::SetKeys {
            hotkey,
            keys: "Ctrl + J".to_owned(),
        },
        (1, Some(hotkey)) => Edit::SetAction { hotkey, action },
        (2, Some(hotkey)) => Edit::SetAction {
            hotkey,
            action: command,
        },
        (3, Some(hotkey)) => Edit::Remove { hotkey },
        (_, after) => Edit::Add {
            after,
            keys: "Ctrl + J".to_owned(),
            action,
        },
    }
}

/// The keys of each hotkey in an invented script, also of those that only look like one.
fn labels(text: &str) -> Vec<&str> {
    text.match_indices("!F")
        .filter_map(|(at, _)| text[at..].find("::").map(|end| &text[at..at + end + 2]))
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 4000, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn given_any_script_when_a_hotkey_changes_then_all_others_and_the_text_around_it_stay(
        text in any_script(),
        kind in 0_u8..5,
        which in any::<prop::sample::Index>(),
    ) {
        let script = Script::from_text(text.clone());
        let edit = edit(&script, kind, which);
        let Ok(changed) = script.apply(&edit) else {
            return Ok(());
        };
        let new = changed.text();

        let own = match &edit {
            Edit::SetKeys { hotkey, .. } | Edit::Remove { hotkey } => Some(format!("{}::", hotkey.keys)),
            Edit::SetAction { .. } | Edit::Add { .. } | Edit::Correct { .. } => None,
        };
        let mut expected = labels(&text);
        expected.retain(|label| Some(*label) != own.as_deref());
        prop_assert_eq!(labels(new), expected);
        for piece in ["; A comment", "x := 1", "return a ; !z::F(1)", "::btw::by the way (", "Broken(\""] {
            prop_assert_eq!(text.matches(piece).count(), new.matches(piece).count());
        }
        if text.contains('\n') {
            let (all, windows) = (new.matches('\n').count(), new.matches("\r\n").count());
            prop_assert_eq!(windows, if text.contains("\r\n") { all } else { 0 });
        }
    }
}

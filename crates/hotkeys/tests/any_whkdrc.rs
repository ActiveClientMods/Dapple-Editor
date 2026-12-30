//! Tests with invented files for `whkd` of all kinds that a change never touches another line.

mod support;

use hotkeys::{BrokenPart, Edit, EditError, HotkeyId, HotkeyText, NewAction, WhkdMistake};
use proptest::prelude::*;
use support::whkd::read;

/// Lines without a hotkey. `whkd` can't read some of them.
const PIECES: &[&str] = &[
    "\n",
    "# A comment\n",
    "   # --- A title ---\n",
    "# alt + x : off\n",
    "\t\n",
    "  h / left : dir # x\n",
    "enter : dir\n",
    "no sign\n",
    "f13 : \n",
    ".pause f14\n",
    "f15 [\n  a : b\n\n",
    "f16 [\n  a-b : c\n ]\n",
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
    let count = file.broken().len();
    let broken = (count > 0).then(|| file.broken()[which.index(count)].id());
    let keys = NEW.to_owned();
    let lines = NewAction::PerProgram("a : b\n\nc : d".to_owned());
    match (kind, hotkey, broken) {
        (0, Some(hotkey), _) => Edit::SetKeys { hotkey, keys },
        (1, Some(hotkey), _) => Edit::SetAction {
            hotkey,
            action: lines,
        },
        (2, Some(hotkey), _) => Edit::SetAction {
            hotkey,
            action: NewAction::Command("focus right".to_owned()),
        },
        (3, Some(hotkey), _) => Edit::Remove { hotkey },
        (4, _, Some(broken)) => Edit::Correct {
            broken,
            text: String::new(),
        },
        (5, _, Some(broken)) => Edit::Correct {
            broken,
            text: "ctrl + j : dir".to_owned(),
        },
        (6, _, Some(broken)) => Edit::Correct {
            broken,
            text: "ctrl + j [\n a : b\n]".to_owned(),
        },
        (7, after, _) => Edit::Add {
            after,
            keys,
            action: lines,
        },
        (_, after, _) => Edit::Add {
            after,
            keys,
            action: NewAction::Code("dir".to_owned()),
        },
    }
}

/// The text without the lines of the hotkey with these keys. If there is none, all lines.
fn without(file: &HotkeyText, keys: Option<&str>) -> Vec<String> {
    let lines = file.text().lines().map(str::to_owned);
    let start = |line: &String| {
        let start = line.trim_start().to_lowercase();
        keys.is_some_and(|keys| {
            start
                .strip_prefix(&keys.to_lowercase())
                .is_some_and(|rest| {
                    rest.trim_start().is_empty() || rest.trim_start().starts_with([':', '['])
                })
        })
    };
    let mut lines: Vec<String> = lines.collect();
    let Some(first) = lines.iter().position(start) else {
        return lines;
    };
    let is_block = !lines[first].contains(':');
    let last = if is_block {
        (first..lines.len()).find(|&index| lines[index].trim_start().starts_with(']'))
    } else {
        Some(first)
    };
    lines.drain(first..=last.unwrap_or(first));
    lines
}

/// The keys of new hotkeys.
const NEW: &str = "Ctrl + J";

proptest! {
    #![proptest_config(ProptestConfig { cases: 6000, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn given_any_file_when_something_changes_then_all_other_lines_stay_in_their_order(
        text in any_file(),
        kind in 0_u8..9,
        which in any::<prop::sample::Index>(),
    ) {
        let file = HotkeyText::from(read(&text).unwrap());
        let edit = edit(&file, kind, which);
        let changed = match file.apply(&edit) {
            Ok(changed) => changed,
            // The last hotkey can't be removed
            Err(EditError::LastOne) => return Ok(()),
            // Without the hotkey above it, whkd would read one that stands too low
            Err(EditError::BrokenFirst) => {
                let is_late = |part: &BrokenPart| part.mistake == WhkdMistake::TooLate || part.text.starts_with(".pause");
                prop_assert!(file.broken().iter().any(is_late));
                return Ok(());
            }
            Err(error) => return Err(TestCaseError::fail(error.to_string())),
        };

        let (old, new) = match &edit {
            Edit::SetKeys { hotkey, .. } => (without(&file, Some(&hotkey.keys)), without(&changed, Some(NEW))),
            Edit::SetAction { hotkey, .. } => {
                (without(&file, Some(&hotkey.keys)), without(&changed, Some(&hotkey.keys)))
            }
            Edit::Remove { hotkey } => (without(&file, Some(&hotkey.keys)), without(&changed, None)),
            Edit::Add { .. } => (without(&file, None), without(&changed, Some(NEW))),
            Edit::Correct { broken, .. } => {
                let mut old = without(&file, None);
                old.drain(broken.first..broken.first + broken.text.lines().count());
                (old, without(&changed, Some(NEW)))
            }
        };
        prop_assert_eq!(old, new);

        let (all, windows) = (changed.text().matches('\n').count(), changed.text().matches("\r\n").count());
        prop_assert_eq!(windows, if text.contains("\r\n") { all } else { 0 });
        let corrected = usize::from(matches!(edit, Edit::Correct { .. }));
        prop_assert!(changed.broken().len() + corrected <= file.broken().len());
    }
}

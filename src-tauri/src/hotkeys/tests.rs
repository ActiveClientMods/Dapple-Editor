//! Tests with invented files on the real disk, and invented programs for hotkeys.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use hotkey_programs::{Checked, RecordError, ScriptError, Started};
use programs::{CommandRunner, Finished, RunError};
use saving::WindowsFiles;
use tempfile::{TempDir, tempdir};

use super::hotkey_edit::{HotkeyName, NewHotkeyAction};
use super::hotkey_file::{
    HotkeyAction, HotkeyGroup, HotkeyProgram as HotkeyProgramName, HotkeyView,
};
use super::*;
use crate::files::comparison::LineKind;
use crate::files::{FileOnDisk, SaveOutcome};

/// An invented file for `whkd`.
const WHKDRC: &str = ".shell cmd\r\nalt + q : komorebic close\r\nalt + oem_1 : dir\r\n";

/// An invented script. Only "komorebic" in it is real.
const SCRIPT: &str = "Komorebic(command) {\r\n    RunWait(\"komorebic.exe \" command, , \"Hide\")\r\n}\r\n\r\n; --- Windows ---\r\n!q:: Komorebic(\"close\") ; Bye\r\n!o:: Reload\r\n\r\n#HotIf WinActive(\"x\")\r\nh:: Beep()\r\n#HotIf\r\n";

/// An invented `AutoHotkey`. It refuses a script with "refuse me".
struct FakeProgram {
    /// The file that it finds.
    found: Option<FoundFile>,
    /// What it says about a file without a mistake.
    checked: Checked,
    /// How starting a script again ends.
    started: Started,
    /// How often a script was started again.
    starts: Arc<AtomicUsize>,
}

impl HotkeyProgram for FakeProgram {
    fn find(&self) -> io::Result<Option<FoundFile>> {
        Ok(self.found.clone())
    }

    fn check_file(&self, script: &Path) -> Result<Checked, ScriptError> {
        if self.checked == Checked::Right
            && fs::read_to_string(script).unwrap().contains("refuse me")
        {
            return Err(ScriptError::Mistake {
                line: 2,
                text: "I said so".to_owned(),
            });
        }
        Ok(self.checked)
    }

    fn start_again(&self, _: &Path) -> io::Result<Started> {
        self.starts.fetch_add(1, Ordering::SeqCst);
        Ok(self.started)
    }
}

/// Records always the same keys.
struct FakeRecorder(Option<String>);

impl KeyRecorder for FakeRecorder {
    fn record(&self) -> Result<Option<String>, RecordError> {
        Ok(self.0.clone())
    }

    fn stop(&self) {}
}

/// Runs nothing.
struct NoCommands;

impl CommandRunner for NoCommands {
    fn run(&self, _: &OsStr, _: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        Err(RunError::NotFound)
    }
}

/// A folder with a file, and what happens around it.
struct Place {
    /// The folder. It is removed at the end of the test.
    folder: TempDir,
    /// The file with the hotkeys.
    path: PathBuf,
    /// The files that `AutoHotkey` and `whkd` find, and whether each runs.
    found: [Option<FoundFile>; 2],
    /// Whether `AutoHotkey` is installed.
    is_installed: bool,
    /// How starting the program again ends.
    started: Started,
    /// How often `AutoHotkey` and `whkd` were started again.
    starts: [Arc<AtomicUsize>; 2],
}

impl Place {
    /// Writes a script, which runs.
    fn with(text: &str) -> Self {
        let mut place = Self::empty();
        place.path = place.write("komorebi.ahk", text);
        place.found[0] = place.found_file(true);
        place
    }

    /// Writes a file for `whkd`, which runs.
    fn with_whkdrc(text: &str) -> Self {
        let mut place = Self::empty();
        place.path = place.write("whkdrc", text);
        place.found[1] = place.found_file(true);
        place
    }

    /// A folder without a file.
    fn empty() -> Self {
        Self {
            folder: tempdir().unwrap(),
            path: PathBuf::new(),
            found: [None, None],
            is_installed: true,
            started: Started::Again,
            starts: Default::default(),
        }
    }

    /// Writes a file and returns its path.
    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.folder.path().join(name);
        fs::write(&path, text).unwrap();
        path
    }

    /// The file, as a program finds it.
    fn found_file(&self, is_running: bool) -> Option<FoundFile> {
        let path = self.path.clone();
        Some(FoundFile { path, is_running })
    }

    /// What the user chose for Dapple in this folder.
    fn preferences(&self) -> Arc<PreferenceStore> {
        let path = self.folder.path().join("preferences.json");
        Arc::new(PreferenceStore::open(Box::new(WindowsFiles), path))
    }

    /// Hotkeys without an open file.
    fn hotkeys(&self) -> Hotkeys {
        let program = |index: usize, checked| {
            Box::new(FakeProgram {
                found: self.found[index].clone(),
                checked,
                started: self.started,
                starts: Arc::clone(&self.starts[index]),
            })
        };
        let checked = if self.is_installed {
            Checked::Right
        } else {
            Checked::Unknown
        };
        let outside = Outside {
            autohotkey: program(0, checked),
            whkd: program(1, Checked::NotNeeded),
            komorebic: Komorebic::new("invented", Arc::new(NoCommands)),
            recorder: Box::new(FakeRecorder(Some("!+h".to_owned()))),
            character_on: |key| (key == 0xBA).then_some('ü'),
            files: Box::new(WindowsFiles),
        };
        Hotkeys::new(
            outside,
            self.folder.path().join("backups"),
            self.preferences(),
        )
    }

    /// Opens the file.
    fn open(&self) -> Hotkeys {
        let hotkeys = self.hotkeys();
        hotkeys.find().unwrap().unwrap();
        hotkeys
    }

    /// The file on the disk.
    fn text(&self) -> String {
        fs::read_to_string(&self.path).unwrap()
    }
}

/// The groups of an editable script and the keys that saving changes.
fn editable(file: HotkeyFile) -> (Vec<HotkeyGroup>, Vec<String>) {
    match file.content {
        HotkeyContent::Editable {
            groups, changes, ..
        } => (groups, changes),
        HotkeyContent::Broken { message, .. } => panic!("{message}"),
    }
}

/// The hotkey at a position.
fn hotkey(file: HotkeyFile, index: usize) -> HotkeyView {
    let (groups, _) = editable(file);
    let mut hotkeys = groups.into_iter().flat_map(|group| group.hotkeys);
    hotkeys.nth(index).unwrap()
}

/// Gives a hotkey other keys.
fn set_keys(index: usize, before: &str, keys: &str) -> HotkeyEdit {
    HotkeyEdit::SetKeys {
        hotkey: HotkeyName {
            index,
            keys: before.to_owned(),
        },
        keys: keys.to_owned(),
    }
}

/// Lets the first hotkey run other code.
fn set_code(code: &str) -> HotkeyEdit {
    HotkeyEdit::SetAction {
        hotkey: HotkeyName {
            index: 0,
            keys: "!q".to_owned(),
        },
        action: NewHotkeyAction::Code {
            code: code.to_owned(),
        },
    }
}

/// The messages of a successful save, and the id of the version from before.
fn saved(outcome: SaveOutcome<HotkeyFile>) -> (Vec<String>, u64) {
    match outcome {
        SaveOutcome::Saved {
            messages, previous, ..
        } => (messages, previous),
        other => panic!("{other:?}"),
    }
}

/// Opening a script.
mod given_a_script {
    use super::*;

    #[test]
    fn when_it_is_opened_then_the_window_gets_its_hotkeys_and_nothing_is_written() {
        let place = Place::with(SCRIPT);
        let file = place.hotkeys().find().unwrap().unwrap();
        assert_eq!(file.text, SCRIPT);
        let (groups, changes) = editable(file.clone());
        assert_eq!(changes, Vec::<String>::new());
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].title.as_deref(), Some("Windows"));
        assert_eq!(groups[1].condition.as_deref(), Some("WinActive(\"x\")"));
        let close = hotkey(file, 0);
        assert_eq!(close.words, ["Alt", "Q"]);
        assert_eq!(close.note.as_deref(), Some("Bye"));
        assert_eq!(
            close.action,
            HotkeyAction::Command {
                command: "close".to_owned()
            }
        );
        assert_eq!(place.text(), SCRIPT);
        assert!(!place.folder.path().join("backups").exists());
    }

    #[test]
    fn when_the_user_chose_another_one_then_that_one_is_opened_as_long_as_it_exists() {
        let place = Place::with(SCRIPT);
        let chosen = place.folder.path().join("chosen.ahk");
        fs::write(&chosen, "!z:: Beep()").unwrap();
        place.preferences().remember_script(&chosen);
        let path = |file: HotkeyFile| PathBuf::from(file.path);
        assert_eq!(path(place.hotkeys().find().unwrap().unwrap()), chosen);
        fs::remove_file(&chosen).unwrap();
        assert_eq!(path(place.hotkeys().find().unwrap().unwrap()), place.path);
    }

    #[test]
    fn when_dapple_cannot_read_it_then_the_line_is_shown_and_nothing_can_be_changed() {
        let place = Place::with("a := 1\r\nReturn, 5\r\n#IfWinActive\r\n!q::Close\r\n");
        let hotkeys = place.hotkeys();
        let file = hotkeys.find().unwrap().unwrap();
        if let HotkeyContent::Broken { message, line } = file.content {
            assert!(!message.is_empty());
            assert!(line.is_some());
        } else {
            panic!("{file:?}");
        }
        assert_eq!(
            hotkeys.edit(set_keys(0, "!q", "!w")),
            Err(NOT_EDITABLE.to_owned())
        );
        assert_eq!(hotkeys.review(), Err(NOT_EDITABLE.to_owned()));
        assert!(!hotkeys.has_changes());
    }

    #[test]
    fn when_keys_are_recorded_then_they_read_like_all_others() {
        let place = Place::with(SCRIPT);
        let recorded = place.hotkeys().record_keys().unwrap();
        assert_eq!(recorded.as_deref(), Some("Alt + Shift + H"));
    }
}

/// Changing hotkeys.
mod given_an_open_script {
    use super::*;

    #[test]
    fn when_a_hotkey_gets_other_keys_then_only_saving_changes_the_script() {
        let place = Place::with(SCRIPT);
        let hotkeys = place.open();

        let file = hotkeys.edit(set_keys(0, "!q", "Alt + W")).unwrap();

        let changed = hotkey(file.clone(), 0);
        assert_eq!(
            (changed.text.as_str(), changed.is_changed),
            ("Alt + W", true)
        );
        assert!(!hotkey(file.clone(), 1).is_changed);
        assert_eq!(editable(file).1, ["Alt + W"]);
        assert!(hotkeys.has_changes());
        assert_eq!(place.text(), SCRIPT);

        let (messages, _) = saved(hotkeys.save().unwrap());

        assert_eq!(messages, ["Saved. AutoHotkey uses the new hotkeys."]);
        assert_eq!(place.text(), SCRIPT.replace("!q", "!w"));
        assert_eq!(place.starts[0].load(Ordering::SeqCst), 1);
        assert!(!hotkeys.has_changes());
    }

    #[test]
    fn when_the_change_is_reviewed_then_only_its_line_differs() {
        let place = Place::with(SCRIPT);
        let hotkeys = place.open();
        hotkeys.edit(set_keys(0, "!q", "!w")).unwrap();
        let parts = hotkeys.review().unwrap();
        let changed = parts
            .iter()
            .flatten()
            .filter(|line| line.kind != LineKind::Same);
        assert_eq!(changed.count(), 2);
    }

    #[test]
    fn when_the_window_knows_an_older_script_then_the_wrong_hotkey_is_not_changed() {
        let place = Place::with(SCRIPT);
        let hotkeys = place.open();
        hotkeys.edit(set_keys(1, "!x", "!w")).unwrap_err();
        assert!(!hotkeys.has_changes());
    }

    #[test]
    fn when_a_letter_alone_is_taken_everywhere_then_the_window_can_warn() {
        let place = Place::with(SCRIPT);
        let hotkeys = place.open();
        let file = hotkeys.edit(set_keys(0, "!q", "q")).unwrap();
        assert!(hotkey(file.clone(), 0).takes_character);
        // This one only works in one window
        assert!(!hotkey(file, 2).takes_character);
    }
}

/// Looking for the file.
mod given_files_for_both_programs {
    use super::*;

    /// The program of the file that is opened, when the file of each program runs or not.
    fn opened(is_script_running: bool, is_whkdrc_running: bool) -> HotkeyProgramName {
        let mut place = Place::with(SCRIPT);
        place.found[0] = place.found_file(is_script_running);
        place.path = place.write("whkdrc", WHKDRC);
        place.found[1] = place.found_file(is_whkdrc_running);
        place.hotkeys().find().unwrap().unwrap().program
    }

    #[test]
    fn when_only_one_runs_then_that_one_is_opened() {
        assert_eq!(opened(true, false), HotkeyProgramName::AutoHotkey);
        assert_eq!(opened(false, true), HotkeyProgramName::Whkd);
    }

    #[test]
    fn when_both_or_none_run_then_the_script_is_opened() {
        assert_eq!(opened(true, true), HotkeyProgramName::AutoHotkey);
        assert_eq!(opened(false, false), HotkeyProgramName::AutoHotkey);
    }

    #[test]
    fn when_there_is_none_then_nothing_is_opened() {
        assert_eq!(Place::empty().hotkeys().find(), Ok(None));
    }
}

/// The other program.
mod given_a_file_for_whkd {
    use super::*;

    #[test]
    fn when_it_is_opened_then_the_keys_have_the_signs_of_the_keyboard() {
        let file = Place::with_whkdrc(WHKDRC)
            .hotkeys()
            .find()
            .unwrap()
            .unwrap();
        assert_eq!(file.program, HotkeyProgramName::Whkd);
        assert_eq!(hotkey(file, 1).words, ["Alt", "Ü"]);
    }

    #[test]
    fn when_it_is_saved_then_only_the_change_is_new_and_whkd_starts_again() {
        let place = Place::with_whkdrc(WHKDRC);
        let hotkeys = place.open();
        hotkeys.edit(set_keys(0, "alt + q", "Win + Enter")).unwrap();
        let action = NewHotkeyAction::PerProgram {
            lines: "a : b".to_owned(),
        };
        let hotkey = HotkeyName {
            index: 1,
            keys: "alt + oem_1".to_owned(),
        };
        let file = hotkeys
            .edit(HotkeyEdit::SetAction { hotkey, action })
            .unwrap();
        assert_eq!(editable(file).1, ["Alt + Ü", "Win + Enter"]);

        let (messages, _) = saved(hotkeys.save().unwrap());

        assert_eq!(messages, ["Saved. whkd uses the new hotkeys."]);
        assert_eq!(
            place.text(),
            ".shell cmd\r\nalt + oem_1 [\r\n    a : b\r\n]\r\nwin + return : komorebic close\r\n"
        );
        let starts = place
            .starts
            .each_ref()
            .map(|one| one.load(Ordering::SeqCst));
        assert_eq!(starts, [0, 1]);
    }

    #[test]
    fn when_whkd_does_not_accept_the_new_one_then_the_user_knows_what_to_do() {
        let mut place = Place::with_whkdrc(WHKDRC);
        place.started = Started::Failed;
        let hotkeys = place.open();
        hotkeys.edit(set_keys(0, "alt + q", "F9")).unwrap();
        let (messages, _) = saved(hotkeys.save().unwrap());
        assert!(messages[0].contains("Restore the backup"), "{messages:?}");
    }

    #[test]
    fn when_it_does_not_start_like_one_then_the_line_is_shown() {
        let place = Place::with_whkdrc("# a\nalt + h : b");
        let file = place.hotkeys().find().unwrap().unwrap();
        assert!(matches!(
            file.content,
            HotkeyContent::Broken { line: Some(2), .. }
        ));
    }

    #[test]
    fn when_it_has_a_line_that_whkd_cannot_read_then_it_can_be_corrected_and_saved() {
        let place = Place::with_whkdrc(".shell cmd\r\nf1 : a\r\nenter : b\r\nf2 : c\r\n");
        let hotkeys = place.hotkeys();
        let file = hotkeys.find().unwrap().unwrap();
        let HotkeyContent::Editable { groups, broken, .. } = file.content else {
            panic!("It can't be edited");
        };
        assert_eq!(groups[0].hotkeys.len(), 2);
        assert_eq!(broken[0].line, 3);

        let edit = HotkeyEdit::Correct {
            broken: broken[0].name.clone(),
            text: broken[0].suggestion.clone().unwrap(),
        };
        assert_eq!(editable(hotkeys.edit(edit).unwrap()).1, ["Enter"]);
        saved(hotkeys.save().unwrap());
        assert_eq!(
            place.text(),
            ".shell cmd\r\nf1 : a\r\nreturn : b\r\nf2 : c\r\n"
        );
    }
}

/// Mistakes in a script.
mod given_a_change_that_autohotkey_refuses {
    use super::*;

    #[test]
    fn when_it_is_saved_then_the_script_stays_and_the_change_waits() {
        let place = Place::with(SCRIPT);
        let hotkeys = place.open();
        hotkeys.edit(set_code("Beep(\"refuse me\")")).unwrap();

        let sentence = hotkeys.save().unwrap_err();

        assert!(sentence.contains("I said so"), "{sentence}");
        assert_eq!(place.text(), SCRIPT);
        assert!(hotkeys.has_changes());
        assert_eq!(place.starts[0].load(Ordering::SeqCst), 0);
    }

    #[test]
    fn when_the_script_was_already_refused_before_then_it_is_saved() {
        let before = format!("{SCRIPT}; refuse me\r\n");
        let place = Place::with(&before);
        let hotkeys = place.open();
        hotkeys.edit(set_keys(0, "!q", "!w")).unwrap();
        saved(hotkeys.save().unwrap());
        assert_eq!(place.text(), before.replace("!q", "!w"));
    }

    #[test]
    fn when_autohotkey_is_missing_then_it_is_saved_and_the_user_knows() {
        let mut place = Place::with(SCRIPT);
        place.is_installed = false;
        place.started = Started::NotRunning;
        let hotkeys = place.open();
        hotkeys.edit(set_keys(0, "!q", "!w")).unwrap();
        let (messages, _) = saved(hotkeys.save().unwrap());
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(messages[0].contains("isn't running this script"));
        assert!(messages[1].starts_with("Nobody looked for mistakes"));
    }
}

/// Somebody else and Dapple change the same script.
mod given_a_script_that_changed_on_the_disk {
    use super::*;

    /// Changes the first hotkey in Dapple and then the script on the disk.
    fn changed_twice(place: &Place, newer: &str) -> Hotkeys {
        let hotkeys = place.open();
        hotkeys.edit(set_keys(0, "!q", "!w")).unwrap();
        fs::write(&place.path, newer).unwrap();
        hotkeys
    }

    #[test]
    fn when_it_is_saved_then_the_version_of_the_others_stays() {
        let place = Place::with(SCRIPT);
        let newer = format!("{SCRIPT}!n:: Beep()\r\n");
        let hotkeys = changed_twice(&place, &newer);
        assert_eq!(hotkeys.compare_with_disk(), Ok(FileOnDisk::Changed));
        assert!(matches!(hotkeys.save(), Ok(SaveOutcome::ChangedOnDisk)));
        assert_eq!(place.text(), newer);
        assert!(hotkeys.has_changes());
    }

    #[test]
    fn when_the_changes_are_made_again_then_saving_keeps_both() {
        let place = Place::with(SCRIPT);
        let newer = format!("{SCRIPT}!n:: Beep()\r\n");
        let hotkeys = changed_twice(&place, &newer);
        assert_eq!(hotkeys.reapply().unwrap().lost, Vec::<String>::new());
        saved(hotkeys.save().unwrap());
        assert_eq!(place.text(), newer.replace("!q", "!w"));
    }

    #[test]
    fn when_the_hotkey_is_gone_then_the_lost_change_is_named() {
        let place = Place::with(SCRIPT);
        let hotkeys = changed_twice(&place, "!n:: Beep()\r\n");
        assert_eq!(hotkeys.reapply().unwrap().lost.len(), 1);
        assert!(!hotkeys.has_changes());
    }

    #[test]
    fn when_the_newer_one_cannot_be_read_then_the_changes_stay() {
        let place = Place::with(SCRIPT);
        let hotkeys = changed_twice(&place, "#IfWinActive\r\n!q::Close\r\n");
        hotkeys.reapply().unwrap_err();
        assert!(hotkeys.has_changes());
    }
}

/// Earlier versions.
mod given_a_saved_script {
    use super::*;

    #[test]
    fn when_the_earlier_version_is_restored_then_every_byte_is_back() {
        let place = Place::with(SCRIPT);
        let hotkeys = place.open();
        hotkeys.edit(set_keys(0, "!q", "!w")).unwrap();
        let (_, previous) = saved(hotkeys.save().unwrap());
        assert_eq!(hotkeys.versions().unwrap().list().unwrap().len(), 1);
        assert_eq!(hotkeys.compare_with_backup(previous).unwrap().len(), 1);

        let (messages, _) = saved(hotkeys.restore(previous).unwrap());

        assert_eq!(messages, ["Restored. AutoHotkey uses the new hotkeys."]);
        assert_eq!(place.text(), SCRIPT);
        assert_eq!(place.starts[0].load(Ordering::SeqCst), 2);
    }

    #[test]
    fn when_settings_have_backups_in_the_same_folder_then_they_do_not_mix() {
        let place = Place::with(SCRIPT);
        let hotkeys = place.open();
        hotkeys.edit(set_keys(0, "!q", "!w")).unwrap();
        saved(hotkeys.save().unwrap());
        let settings = Versions::new(hotkeys.backup_store(), place.path.with_extension("json"));
        assert_eq!(settings.list(), Ok(Vec::new()));
    }
}

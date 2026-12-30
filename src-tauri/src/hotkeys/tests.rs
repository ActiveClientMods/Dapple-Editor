//! Tests with invented scripts on the real disk, and an invented `AutoHotkey`.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use autohotkey::{Checked, RecordError, ScriptError, Started};
use programs::{CommandRunner, Finished, RunError};
use saving::WindowsFiles;
use tempfile::{TempDir, tempdir};

use super::hotkey_edit::{HotkeyName, NewHotkeyAction};
use super::hotkey_file::{HotkeyAction, HotkeyGroup, HotkeyView};
use super::*;
use crate::files::comparison::LineKind;
use crate::files::{FileOnDisk, SaveOutcome};

/// An invented script. Only "komorebic" in it is real.
const SCRIPT: &str = "Komorebic(command) {\r\n    RunWait(\"komorebic.exe \" command, , \"Hide\")\r\n}\r\n\r\n; --- Windows ---\r\n!q:: Komorebic(\"close\") ; Bye\r\n!o:: Reload\r\n\r\n#HotIf WinActive(\"x\")\r\nh:: Beep()\r\n#HotIf\r\n";

/// An invented `AutoHotkey`. It refuses a script with "refuse me".
struct FakeProgram {
    /// The script that it finds.
    found: Option<PathBuf>,
    /// Whether it is installed and can look for mistakes.
    is_installed: bool,
    /// How starting a script again ends.
    started: Started,
    /// How often a script was started again.
    starts: Arc<AtomicUsize>,
}

impl HotkeyProgram for FakeProgram {
    fn find(&self) -> io::Result<Option<PathBuf>> {
        Ok(self.found.clone())
    }

    fn check_file(&self, script: &Path) -> Result<Checked, ScriptError> {
        if !self.is_installed {
            return Ok(Checked::Unknown);
        }
        if fs::read_to_string(script).unwrap().contains("refuse me") {
            return Err(ScriptError::Mistake {
                line: 2,
                text: "I said so".to_owned(),
            });
        }
        Ok(Checked::Right)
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

/// A folder with a script, and what happens around it.
struct Place {
    /// The folder. It is removed at the end of the test.
    folder: TempDir,
    /// The script.
    path: PathBuf,
    /// Whether `AutoHotkey` is installed.
    is_installed: bool,
    /// How starting the script again ends.
    started: Started,
    /// How often it was started again.
    starts: Arc<AtomicUsize>,
}

impl Place {
    /// Writes the script.
    fn with(text: &str) -> Self {
        let folder = tempdir().unwrap();
        let path = folder.path().join("komorebi.ahk");
        fs::write(&path, text).unwrap();
        Self {
            folder,
            path,
            is_installed: true,
            started: Started::Again,
            starts: Arc::default(),
        }
    }

    /// What the user chose for Dapple in this folder.
    fn preferences(&self) -> Arc<PreferenceStore> {
        let path = self.folder.path().join("preferences.json");
        Arc::new(PreferenceStore::open(Box::new(WindowsFiles), path))
    }

    /// Hotkeys without an open script.
    fn hotkeys(&self) -> Hotkeys {
        let program = FakeProgram {
            found: Some(self.path.clone()),
            is_installed: self.is_installed,
            started: self.started,
            starts: Arc::clone(&self.starts),
        };
        let outside = Outside {
            program: Box::new(program),
            komorebic: Komorebic::new("invented", Arc::new(NoCommands)),
            recorder: Box::new(FakeRecorder(Some("!+h".to_owned()))),
            files: Box::new(WindowsFiles),
        };
        Hotkeys::new(
            outside,
            self.folder.path().join("backups"),
            self.preferences(),
        )
    }

    /// Opens the script.
    fn open(&self) -> Hotkeys {
        let hotkeys = self.hotkeys();
        hotkeys.find().unwrap().unwrap();
        hotkeys
    }

    /// The script on the disk.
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
        assert_eq!(place.starts.load(Ordering::SeqCst), 1);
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
        assert_eq!(place.starts.load(Ordering::SeqCst), 0);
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
        assert_eq!(place.starts.load(Ordering::SeqCst), 2);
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

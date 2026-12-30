import { invoke } from "@tauri-apps/api/core";
import type { Backend } from "./backend";
import type { AboutDapple } from "./generated/AboutDapple";
import type { ComparedLine } from "./generated/ComparedLine";
import type { Desktop } from "./generated/Desktop";
import type { EarlierVersion } from "./generated/EarlierVersion";
import type { FileCheck } from "./generated/FileCheck";
import type { FileOnDisk } from "./generated/FileOnDisk";
import type { OpenWindow } from "./generated/OpenWindow";
import type { Preferences } from "./generated/Preferences";
import type { Reapplied } from "./generated/Reapplied";
import type { Review } from "./generated/Review";
import type { SaveOutcome } from "./generated/SaveOutcome";
import type { Setting } from "./generated/Setting";
import type { SettingChange } from "./generated/SettingChange";
import type { SettingsEdit } from "./generated/SettingsEdit";
import type { SettingsFile } from "./generated/SettingsFile";
import type { WindowEntry } from "./generated/WindowEntry";
import { TauriHotkeyBackend } from "./tauri-hotkey-backend";
import { TauriProfileBackend } from "./tauri-profile-backend";

/** Talks to the Rust part through Tauri. */
export class TauriBackend implements Backend {
  /** The same for the script with the hotkeys. */
  readonly hotkeys = new TauriHotkeyBackend();

  /** Settings files that are kept under a name. */
  readonly profiles = new TauriProfileBackend();

  /**
   * Writes an entry to the log file.
   *
   * @param entry - The entry.
   * @returns A promise that is done when it is written.
   */
  writeLog(entry: WindowEntry): Promise<void> {
    return invoke("write_log", { entry });
  }

  /**
   * Opens the log file in the program that Windows uses for it.
   *
   * @returns A promise that is done when the program starts.
   */
  openLog(): Promise<void> {
    return invoke("open_log");
  }

  /**
   * Tells the version of the app and what the user chose for it.
   *
   * @returns Both, and why the preferences couldn't be read.
   */
  describeDapple(): Promise<AboutDapple> {
    return invoke("describe_dapple");
  }

  /**
   * Keeps other preferences and uses them at once.
   *
   * @param preferences - All of them.
   * @returns Those that count now.
   */
  changePreferences(preferences: Preferences): Promise<Preferences> {
    return invoke("change_preferences", { preferences });
  }

  /**
   * Opens the settings file that komorebi uses.
   *
   * @returns The file, or nothing if there is none yet.
   */
  findFile(): Promise<SettingsFile | null> {
    return invoke("find_settings");
  }

  /**
   * Lets the user choose a settings file and opens it. If changes would be lost, it asks first.
   *
   * @returns The file, or nothing if the user chose none or keeps the changes.
   */
  chooseFile(): Promise<SettingsFile | null> {
    return invoke("choose_settings");
  }

  /**
   * Reads the open file again. Its changes are gone then.
   *
   * @param dropsChanges - Whether the user already agreed to that. Otherwise they are asked first.
   * @returns The file as it is now, or nothing if the user keeps the changes.
   */
  readFileAgain(dropsChanges: boolean): Promise<SettingsFile | null> {
    return invoke("read_settings_again", { dropsChanges });
  }

  /**
   * Opens the settings file in the program that Windows uses for it.
   *
   * @returns A promise that is done when the program starts.
   */
  openOutside(): Promise<void> {
    return invoke("open_in_editor");
  }

  /**
   * Describes all settings that the installed komorebi knows.
   *
   * @returns The descriptions.
   */
  describeSettings(): Promise<Setting[]> {
    return invoke("describe_settings");
  }

  /**
   * Lists the connected monitors.
   *
   * @returns The monitors, and whether komorebi named them.
   */
  describeDesktop(): Promise<Desktop> {
    return invoke("describe_desktop");
  }

  /**
   * Lists the windows that komorebi arranges. Their titles must not get into the log.
   *
   * @returns The windows.
   */
  listWindows(): Promise<OpenWindow[]> {
    return invoke("list_windows");
  }

  /**
   * Changes one setting. Nothing is saved yet.
   *
   * @param edit - The change.
   * @returns The file with all changes.
   */
  editFile(edit: SettingsEdit): Promise<SettingsFile> {
    return invoke("edit_settings", { edit });
  }

  /**
   * Takes the last change back.
   *
   * @returns The file without it.
   */
  undoEdit(): Promise<SettingsFile> {
    return invoke("undo_edit");
  }

  /**
   * Brings the last undone change back.
   *
   * @returns The file with it.
   */
  redoEdit(): Promise<SettingsFile> {
    return invoke("redo_edit");
  }

  /**
   * Shows what saving would do.
   *
   * @returns Problems, warnings and the lines that change.
   */
  reviewSettings(): Promise<Review> {
    return invoke("review_settings");
  }

  /**
   * Checks the whole file with all changes, not only what was changed.
   *
   * @returns What was found, with the lines.
   */
  checkSettings(): Promise<FileCheck> {
    return invoke("check_settings");
  }

  /**
   * Lets komorebi show the changes before they are saved, or what the file says if the user doesn't want that.
   *
   * @returns A promise that is done when komorebi shows them.
   */
  showChanges(): Promise<void> {
    return invoke("show_changes");
  }

  /**
   * Saves all changes.
   *
   * @returns How it ended.
   */
  saveFile(): Promise<SaveOutcome<SettingsFile>> {
    return invoke("save_settings");
  }

  /**
   * Looks whether another program changed the open file.
   *
   * @returns How the file on the disk compares with the one that was opened.
   */
  compareWithDisk(): Promise<FileOnDisk> {
    return invoke("compare_with_disk");
  }

  /**
   * Reads the open file again and makes the changes in it once more.
   *
   * @returns The file, and the changes that don't fit any more.
   */
  reapplyChanges(): Promise<Reapplied<SettingsFile, SettingChange>> {
    return invoke("reapply_changes");
  }

  /**
   * Lists the earlier versions of the open file.
   *
   * @returns The versions, the newest one first.
   */
  listBackups(): Promise<EarlierVersion[]> {
    return invoke("list_backups");
  }

  /**
   * Shows which lines change when an earlier version is restored.
   *
   * @param id - The version.
   * @returns The lines, in parts that belong together.
   */
  compareWithBackup(id: number): Promise<ComparedLine[][]> {
    return invoke("compare_with_backup", { id });
  }

  /**
   * Deletes earlier versions for good. It asks first.
   *
   * @param id - The version. Without one, all versions of the open file are deleted.
   * @returns Whether the user agreed.
   */
  deleteBackups(id?: number): Promise<boolean> {
    return invoke("delete_backups", { id });
  }

  /**
   * Replaces the file by an earlier version. If changes would be lost, it asks first.
   *
   * @param id - The version.
   * @returns How it ended, or nothing if the user keeps the changes.
   */
  restoreBackup(id: number): Promise<SaveOutcome<SettingsFile> | null> {
    return invoke("restore_backup", { id });
  }
}

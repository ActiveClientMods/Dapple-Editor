/**
 * What the window can ask of the Rust part and hear from it. All calls go through here, so tests
 * can replace the Rust part.
 *
 * A call that fails rejects with a sentence for the user, see `describe-failure.ts`.
 *
 * @packageDocumentation
 */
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
import type { SettingsEdit } from "./generated/SettingsEdit";
import type { SettingsFile } from "./generated/SettingsFile";
import type { WindowEntry } from "./generated/WindowEntry";

/** The Rust part of the app, as the window sees it. */
export interface Backend {
  /**
   * Writes an entry to the log file. It must not hold settings or titles of windows.
   *
   * @param entry - The entry.
   * @returns A promise that is done when it is written.
   */
  writeLog(entry: WindowEntry): Promise<void>;

  /**
   * Opens the log file in the program that Windows uses for it.
   *
   * @returns A promise that is done when the program starts.
   */
  openLog(): Promise<void>;

  /**
   * Tells the version of the app and what the user chose for it.
   *
   * @returns Both, and why the preferences couldn't be read.
   */
  describeDapple(): Promise<AboutDapple>;

  /**
   * Keeps other preferences and uses them at once.
   *
   * @param preferences - All of them.
   * @returns Those that count now.
   */
  changePreferences(preferences: Preferences): Promise<Preferences>;

  /**
   * Opens the settings file that komorebi uses.
   *
   * @returns The file, or nothing if there is none yet.
   */
  findSettings(): Promise<SettingsFile | null>;

  /**
   * Lets the user choose a settings file and opens it. If changes would be lost, it asks first.
   *
   * @returns The file, or nothing if the user chose none or keeps the changes.
   */
  chooseSettings(): Promise<SettingsFile | null>;

  /**
   * Reads the open file again. Its changes are gone then.
   *
   * @param dropsChanges - Whether the user already agreed to that. Otherwise they are asked first.
   * @returns The file as it is now, or nothing if the user keeps the changes.
   */
  readSettingsAgain(dropsChanges: boolean): Promise<SettingsFile | null>;

  /**
   * Opens the settings file in the program that Windows uses for it.
   *
   * @returns A promise that is done when the program starts.
   */
  openInEditor(): Promise<void>;

  /**
   * Describes all settings that the installed komorebi knows.
   *
   * @returns The descriptions.
   */
  describeSettings(): Promise<Setting[]>;

  /**
   * Lists the connected monitors.
   *
   * @returns The monitors, and whether komorebi named them.
   */
  describeDesktop(): Promise<Desktop>;

  /**
   * Lists the windows that komorebi arranges. Their titles must not get into the log.
   *
   * @returns The windows.
   */
  listWindows(): Promise<OpenWindow[]>;

  /**
   * Changes one setting. Nothing is saved yet.
   *
   * @param edit - The change.
   * @returns The file with all changes.
   */
  editSettings(edit: SettingsEdit): Promise<SettingsFile>;

  /**
   * Takes the last change back.
   *
   * @returns The file without it.
   */
  undoEdit(): Promise<SettingsFile>;

  /**
   * Brings the last undone change back.
   *
   * @returns The file with it.
   */
  redoEdit(): Promise<SettingsFile>;

  /**
   * Shows what saving would do.
   *
   * @returns Problems, warnings and the lines that change.
   */
  reviewSettings(): Promise<Review>;

  /**
   * Checks the whole file with all changes, not only what was changed.
   *
   * @returns What was found, with the lines.
   */
  checkSettings(): Promise<FileCheck>;

  /**
   * Lets komorebi show the changes before they are saved, or what the file says if the user doesn't want that.
   *
   * @returns A promise that is done when komorebi shows them.
   */
  showChanges(): Promise<void>;

  /**
   * Saves all changes.
   *
   * @returns How it ended.
   */
  saveSettings(): Promise<SaveOutcome>;

  /**
   * Looks whether another program changed the open file.
   *
   * @returns How the file on the disk compares with the one that was opened.
   */
  compareWithDisk(): Promise<FileOnDisk>;

  /**
   * Reads the open file again and makes the changes in it once more.
   *
   * @returns The file, and the changes that don't fit any more.
   */
  reapplyChanges(): Promise<Reapplied>;

  /**
   * Lists the earlier versions of the open file.
   *
   * @returns The versions, the newest one first.
   */
  listBackups(): Promise<EarlierVersion[]>;

  /**
   * Shows which lines change when an earlier version is restored.
   *
   * @param id - The version.
   * @returns The lines, in parts that belong together.
   */
  compareWithBackup(id: number): Promise<ComparedLine[][]>;

  /**
   * Deletes earlier versions for good. It asks first.
   *
   * @param id - The version. Without one, all versions of the open file are deleted.
   * @returns Whether the user agreed.
   */
  deleteBackups(id?: number): Promise<boolean>;

  /**
   * Replaces the file by an earlier version. If changes would be lost, it asks first.
   *
   * @param id - The version.
   * @returns How it ended, or nothing if the user keeps the changes.
   */
  restoreBackup(id: number): Promise<SaveOutcome | null>;
}

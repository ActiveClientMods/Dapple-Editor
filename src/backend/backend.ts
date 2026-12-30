/**
 * What the window can ask of the Rust part and hear from it. All calls go through here, so tests
 * can replace the Rust part.
 *
 * A call that fails rejects with a sentence for the user, see `describe-failure.ts`.
 *
 * @packageDocumentation
 */
import type { FileBackend } from "./file-backend";
import type { AboutDapple } from "./generated/AboutDapple";
import type { Desktop } from "./generated/Desktop";
import type { FileCheck } from "./generated/FileCheck";
import type { OpenWindow } from "./generated/OpenWindow";
import type { Preferences } from "./generated/Preferences";
import type { Review } from "./generated/Review";
import type { Setting } from "./generated/Setting";
import type { SettingChange } from "./generated/SettingChange";
import type { SettingsEdit } from "./generated/SettingsEdit";
import type { SettingsFile } from "./generated/SettingsFile";
import type { HotkeyBackend } from "./hotkey-backend";
import type { ProfileBackend } from "./profile-backend";
import type { WindowEntry } from "./generated/WindowEntry";

/** The Rust part of the app, as the window sees it. */
export interface Backend extends FileBackend<SettingsFile, SettingsEdit, SettingChange> {
  /** The same for the script with the hotkeys. */
  readonly hotkeys: HotkeyBackend;

  /** Settings files that are kept under a name. */
  readonly profiles: ProfileBackend;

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
}

/**
 * What the window can ask of the Rust part and hear from it. All calls go through here, so tests
 * can replace the Rust part.
 *
 * A call that fails rejects with a sentence for the user, see `describe-failure.ts`.
 *
 * @packageDocumentation
 */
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
   * Opens the settings file that komorebi uses.
   *
   * @returns The file, or nothing if there is none yet.
   */
  findSettings(): Promise<SettingsFile | null>;

  /**
   * Lets the user choose a settings file and opens it.
   *
   * @returns The file, or nothing if the user chose none.
   */
  chooseSettings(): Promise<SettingsFile | null>;

  /**
   * Reads the open file again.
   *
   * @returns The file as it is now.
   */
  readSettingsAgain(): Promise<SettingsFile>;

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
}

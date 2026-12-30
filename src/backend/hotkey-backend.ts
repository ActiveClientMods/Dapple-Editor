import type { FileBackend } from "./file-backend";
import type { ArgumentInfo } from "./generated/ArgumentInfo";
import type { CommandInfo } from "./generated/CommandInfo";
import type { ComparedLine } from "./generated/ComparedLine";
import type { HotkeyEdit } from "./generated/HotkeyEdit";
import type { HotkeyFile } from "./generated/HotkeyFile";

/** What the window can do with the script that has the hotkeys. A lost change is named by its keys. */
export interface HotkeyBackend extends FileBackend<HotkeyFile, HotkeyEdit, string> {
  /**
   * Shows which lines of the script saving would change.
   *
   * @returns The lines, in parts that belong together.
   */
  reviewHotkeys(): Promise<ComparedLine[][]>;

  /**
   * Waits until the user presses keys.
   *
   * @returns The keys as people read them, or nothing if the user pressed none or it was stopped.
   */
  recordKeys(): Promise<string | null>;

  /**
   * Ends the waiting for keys. Does nothing if there is none.
   *
   * @returns A promise that is done at once.
   */
  stopRecording(): Promise<void>;

  /**
   * Lists the commands of komorebi that a hotkey can run.
   *
   * @returns The commands of the installed version.
   */
  listCommands(): Promise<CommandInfo[]>;

  /**
   * Describes what a command needs.
   *
   * @param name - The name of the command.
   * @returns What has to follow its name.
   */
  describeCommand(name: string): Promise<ArgumentInfo[]>;
}

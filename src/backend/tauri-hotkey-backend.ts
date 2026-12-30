import { invoke } from "@tauri-apps/api/core";
import type { ArgumentInfo } from "./generated/ArgumentInfo";
import type { CommandInfo } from "./generated/CommandInfo";
import type { ComparedLine } from "./generated/ComparedLine";
import type { EarlierVersion } from "./generated/EarlierVersion";
import type { FileOnDisk } from "./generated/FileOnDisk";
import type { HotkeyEdit } from "./generated/HotkeyEdit";
import type { HotkeyFile } from "./generated/HotkeyFile";
import type { Reapplied } from "./generated/Reapplied";
import type { SaveOutcome } from "./generated/SaveOutcome";
import type { HotkeyBackend } from "./hotkey-backend";

/** Asks the Rust part about the script with the hotkeys through Tauri. */
export class TauriHotkeyBackend implements HotkeyBackend {
  /**
   * Opens the file that is used now.
   *
   * @returns The file, or nothing if there is none yet.
   */
  findFile(): Promise<HotkeyFile | null> {
    return invoke("find_hotkeys");
  }

  /**
   * Lets the user choose a file and opens it. If changes would be lost, it asks first.
   *
   * @returns The file, or nothing if the user chose none or keeps the changes.
   */
  chooseFile(): Promise<HotkeyFile | null> {
    return invoke("choose_hotkeys");
  }

  /**
   * Reads the open file again. Its changes are gone then.
   *
   * @param dropsChanges - Whether the user already agreed to that. Otherwise they are asked first.
   * @returns The file as it is now, or nothing if the user keeps the changes.
   */
  readFileAgain(dropsChanges: boolean): Promise<HotkeyFile | null> {
    return invoke("read_hotkeys_again", { dropsChanges });
  }

  /**
   * Shows the file in another program: a text editor, or its folder if opening it would run it.
   *
   * @returns A promise that is done when the program starts.
   */
  openOutside(): Promise<void> {
    return invoke("show_hotkeys_in_folder");
  }

  /**
   * Makes one change. Nothing is saved yet.
   *
   * @param edit - The change.
   * @returns The file with all changes.
   */
  editFile(edit: HotkeyEdit): Promise<HotkeyFile> {
    return invoke("edit_hotkeys", { edit });
  }

  /**
   * Takes the last change back.
   *
   * @returns The file without it.
   */
  undoEdit(): Promise<HotkeyFile> {
    return invoke("undo_hotkeys");
  }

  /**
   * Brings the last undone change back.
   *
   * @returns The file with it.
   */
  redoEdit(): Promise<HotkeyFile> {
    return invoke("redo_hotkeys");
  }

  /**
   * Saves all changes.
   *
   * @returns How it ended.
   */
  saveFile(): Promise<SaveOutcome<HotkeyFile>> {
    return invoke("save_hotkeys");
  }

  /**
   * Looks whether another program changed the open file.
   *
   * @returns How the file on the disk compares with the one that was opened.
   */
  compareWithDisk(): Promise<FileOnDisk> {
    return invoke("compare_hotkeys_with_disk");
  }

  /**
   * Reads the open file again and makes the changes in it once more.
   *
   * @returns The file, and the changes that don't fit any more.
   */
  reapplyChanges(): Promise<Reapplied<HotkeyFile, string>> {
    return invoke("reapply_hotkeys");
  }

  /**
   * Lists the earlier versions of the open file.
   *
   * @returns The versions, the newest one first.
   */
  listBackups(): Promise<EarlierVersion[]> {
    return invoke("list_hotkey_backups");
  }

  /**
   * Shows which lines change when an earlier version is restored.
   *
   * @param id - The version.
   * @returns The lines, in parts that belong together.
   */
  compareWithBackup(id: number): Promise<ComparedLine[][]> {
    return invoke("compare_with_hotkey_backup", { id });
  }

  /**
   * Deletes earlier versions for good. It asks first.
   *
   * @param id - The version. Without one, all versions of the open file are deleted.
   * @returns Whether the user agreed.
   */
  deleteBackups(id?: number): Promise<boolean> {
    return invoke("delete_hotkey_backups", { id });
  }

  /**
   * Replaces the file by an earlier version. If changes would be lost, it asks first.
   *
   * @param id - The version.
   * @returns How it ended, or nothing if the user keeps the changes.
   */
  restoreBackup(id: number): Promise<SaveOutcome<HotkeyFile> | null> {
    return invoke("restore_hotkey_backup", { id });
  }

  /**
   * Shows which lines of the script saving would change.
   *
   * @returns The lines, in parts that belong together.
   */
  reviewHotkeys(): Promise<ComparedLine[][]> {
    return invoke("review_hotkeys");
  }

  /**
   * Waits until the user presses keys.
   *
   * @returns The keys as people read them, or nothing if the user pressed none or it was stopped.
   */
  recordKeys(): Promise<string | null> {
    return invoke("record_keys");
  }

  /**
   * Ends the waiting for keys. Does nothing if there is none.
   *
   * @returns A promise that is done at once.
   */
  stopRecording(): Promise<void> {
    return invoke("stop_recording");
  }

  /**
   * Lists the commands of komorebi that a hotkey can run.
   *
   * @returns The commands of the installed version.
   */
  listCommands(): Promise<CommandInfo[]> {
    return invoke("list_commands");
  }

  /**
   * Describes what a command needs.
   *
   * @param name - The name of the command.
   * @returns What has to follow its name.
   */
  describeCommand(name: string): Promise<ArgumentInfo[]> {
    return invoke("describe_command", { name });
  }
}

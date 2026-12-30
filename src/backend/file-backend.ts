import type { ComparedLine } from "./generated/ComparedLine";
import type { EarlierVersion } from "./generated/EarlierVersion";
import type { FileOnDisk } from "./generated/FileOnDisk";
import type { Reapplied } from "./generated/Reapplied";
import type { SaveOutcome } from "./generated/SaveOutcome";

/** What the window can do with a file: open it, change it, save it, and bring earlier versions back. */
export interface FileBackend<File, Edit, Lost> {
  /**
   * Opens the file that is used now.
   *
   * @returns The file, or nothing if there is none yet.
   */
  findFile(): Promise<File | null>;

  /**
   * Lets the user choose a file and opens it. If changes would be lost, it asks first.
   *
   * @returns The file, or nothing if the user chose none or keeps the changes.
   */
  chooseFile(): Promise<File | null>;

  /**
   * Reads the open file again. Its changes are gone then.
   *
   * @param dropsChanges - Whether the user already agreed to that. Otherwise they are asked first.
   * @returns The file as it is now, or nothing if the user keeps the changes.
   */
  readFileAgain(dropsChanges: boolean): Promise<File | null>;

  /**
   * Shows the file in another program: a text editor, or its folder if opening it would run it.
   *
   * @returns A promise that is done when the program starts.
   */
  openOutside(): Promise<void>;

  /**
   * Makes one change. Nothing is saved yet.
   *
   * @param edit - The change.
   * @returns The file with all changes.
   */
  editFile(edit: Edit): Promise<File>;

  /**
   * Takes the last change back.
   *
   * @returns The file without it.
   */
  undoEdit(): Promise<File>;

  /**
   * Brings the last undone change back.
   *
   * @returns The file with it.
   */
  redoEdit(): Promise<File>;

  /**
   * Saves all changes.
   *
   * @returns How it ended.
   */
  saveFile(): Promise<SaveOutcome<File>>;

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
  reapplyChanges(): Promise<Reapplied<File, Lost>>;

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
  restoreBackup(id: number): Promise<SaveOutcome<File> | null>;
}

import type { Backend } from "../backend/backend";
import type { SettingChange } from "../backend/generated/SettingChange";
import type { SettingsEdit } from "../backend/generated/SettingsEdit";
import type { SettingsFile } from "../backend/generated/SettingsFile";
import { Steps } from "./steps.svelte";

/** The parts of the backend that open and change files. */
type FileBackend = Pick<
  Backend,
  "findSettings" | "chooseSettings" | "readSettingsAgain" | "openInEditor" | "editSettings" | "undoEdit" | "redoEdit"
>;

/** The settings file that is open, with the changes that are not saved yet. */
export class OpenFile {
  /** Opens and changes the files. */
  readonly #backend: FileBackend;

  /** Everything that happens to the file, one after the other. */
  readonly steps = new Steps();

  /** How often a file was read from the disk or written to it. What was known about it before is old then. */
  readings = $state(0);

  /** The file. While there is none, nothing can be edited. */
  file = $state.raw<SettingsFile>();

  /**
   * Starts without a file.
   *
   * @param backend - Opens and changes the files.
   */
  constructor(backend: FileBackend) {
    this.#backend = backend;
  }

  /**
   * What differs from the file on the disk.
   *
   * @returns The changes. There are none while the file can't be edited.
   */
  get changes(): readonly SettingChange[] {
    return this.file?.content.kind === "editable" ? this.file.content.changes : [];
  }

  /**
   * Whether there is a change to take back.
   *
   * @returns True after a change.
   */
  get canUndo(): boolean {
    return this.file?.content.kind === "editable" && this.file.content.canUndo;
  }

  /**
   * Whether there is an undone change to bring back.
   *
   * @returns True after undoing one.
   */
  get canRedo(): boolean {
    return this.file?.content.kind === "editable" && this.file.content.canRedo;
  }

  /**
   * Opens the file that komorebi uses.
   *
   * @returns A promise that is done when it is open or the reason is known.
   */
  find(): Promise<void> {
    return this.#loadBy(() => this.#backend.findSettings());
  }

  /**
   * Lets the user choose a file. If they choose none, or keep their changes, the one from before stays.
   *
   * @returns A promise that is done when it is open or the reason is known.
   */
  choose(): Promise<void> {
    return this.#loadBy(() => this.#backend.chooseSettings());
  }

  /**
   * Reads the file again, unless the user wants to keep their changes.
   *
   * @returns A promise that is done when it is open or the reason is known.
   */
  readAgain(): Promise<void> {
    return this.#loadBy(() => this.#backend.readSettingsAgain(false));
  }

  /**
   * Opens the file in the program that Windows uses for it.
   *
   * @returns A promise that is done when the program starts or the reason is known.
   */
  openInEditor(): Promise<void> {
    return this.steps.run(() => this.#backend.openInEditor());
  }

  /**
   * Changes one setting. Nothing is saved yet.
   *
   * @param edit - Works out the change when all earlier ones are done.
   * @returns A promise that is done when it is changed or the reason is known.
   */
  edit(edit: () => SettingsEdit): Promise<void> {
    return this.#replaceBy(() => this.#backend.editSettings(edit()));
  }

  /**
   * Takes the last change back, also one that is still waiting.
   *
   * @returns A promise that is done when it is gone.
   */
  undo(): Promise<void> {
    return this.#replaceBy(async () => (this.canUndo ? this.#backend.undoEdit() : null));
  }

  /**
   * Brings the last undone change back.
   *
   * @returns A promise that is done when it is there.
   */
  redo(): Promise<void> {
    return this.#replaceBy(async () => (this.canRedo ? this.#backend.redoEdit() : null));
  }

  /**
   * Shows a file as it was just read from the disk or written to it.
   *
   * @param file - The file.
   */
  load(file: SettingsFile): void {
    this.file = file;
    this.readings++;
  }

  /**
   * Reads a file, if there is one.
   *
   * @param read - Reads it.
   * @returns A promise that is done when it is there or the reason is known.
   */
  #loadBy(read: () => Promise<SettingsFile | null>): Promise<void> {
    return this.steps.run(async () => {
      const file = await read();
      if (file) this.load(file);
    });
  }

  /**
   * Shows another state of the file, if there is one.
   *
   * @param change - Changes it.
   * @returns A promise that is done when it is there or the reason is known.
   */
  #replaceBy(change: () => Promise<SettingsFile | null>): Promise<void> {
    return this.steps.run(async () => {
      this.file = (await change()) ?? this.file;
    });
  }
}

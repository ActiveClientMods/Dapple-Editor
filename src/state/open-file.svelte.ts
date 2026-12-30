import type { FileBackend } from "../backend/file-backend";
import { describeFailure } from "../backend/describe-failure";
import type { SettingsEdit } from "../backend/generated/SettingsEdit";
import type { SettingsFile } from "../backend/generated/SettingsFile";
import { Steps } from "./steps.svelte";

/** What every file has that Dapple can open. */
export interface EditableFile {
  /** Where it is. */
  readonly path: string;
  /** Its text with all changes. */
  readonly text: string;
  /** What can be done with it. */
  readonly content:
    | {
        /** It can be edited. */
        readonly kind: "editable";
        /** What differs from the file on the disk. */
        readonly changes: readonly unknown[];
        /** Whether there is a change to take back. */
        readonly canUndo: boolean;
        /** Whether there is an undone change to bring back. */
        readonly canRedo: boolean;
      }
    | {
        /** Something has to be corrected in a text editor first. */
        readonly kind: "broken";
        /** What is wrong, as a sentence for the user. */
        readonly message: string;
      };
}

/** What the changes of a file are. */
export type ChangeOf<File extends EditableFile> =
  Extract<File["content"], { kind: "editable" }> extends { readonly changes: readonly (infer Change)[] }
    ? Change
    : never;

/** The parts of the backend that open and change files. */
type OpeningBackend<File, Edit> = Pick<
  FileBackend<File, Edit, unknown>,
  "findFile" | "chooseFile" | "readFileAgain" | "openOutside" | "editFile" | "undoEdit" | "redoEdit"
>;

/** A file that is open, with the changes that are not saved yet. Without other types, it is the settings file. */
export class OpenFile<File extends EditableFile = SettingsFile, Edit = SettingsEdit> {
  /** Opens and changes the files. */
  readonly #backend: OpeningBackend<File, Edit>;

  /** Everything that happens to the file, one after the other. */
  readonly steps = new Steps();

  /** How often a file was read from the disk or written to it. What was known about it before is old then. */
  readings = $state(0);

  /** The file. While there is none, nothing can be edited. */
  file = $state.raw<File>();

  /**
   * Starts without a file.
   *
   * @param backend - Opens and changes the files.
   */
  constructor(backend: OpeningBackend<File, Edit>) {
    this.#backend = backend;
  }

  /**
   * What can be done with the file.
   *
   * @returns Its content with the changes, unless it can't be edited.
   */
  get #editable(): Extract<EditableFile["content"], { kind: "editable" }> | undefined {
    const content: EditableFile["content"] | undefined = this.file?.content;
    return content?.kind === "editable" ? content : undefined;
  }

  /**
   * What differs from the file on the disk.
   *
   * @returns The changes. There are none while the file can't be edited.
   */
  get changes(): readonly ChangeOf<File>[] {
    return (this.#editable?.changes ?? []) as readonly ChangeOf<File>[];
  }

  /**
   * Whether there is a change to take back.
   *
   * @returns True after a change.
   */
  get canUndo(): boolean {
    return this.#editable?.canUndo ?? false;
  }

  /**
   * Whether there is an undone change to bring back.
   *
   * @returns True after undoing one.
   */
  get canRedo(): boolean {
    return this.#editable?.canRedo ?? false;
  }

  /**
   * Opens the file that is used now.
   *
   * @returns A promise that is done when it is open or the reason is known.
   */
  find(): Promise<void> {
    return this.#loadBy(() => this.#backend.findFile());
  }

  /**
   * Lets the user choose a file. If they choose none, or keep their changes, the one from before stays.
   *
   * @returns A promise that is done when it is open or the reason is known.
   */
  choose(): Promise<void> {
    return this.#loadBy(() => this.#backend.chooseFile());
  }

  /**
   * Reads the file again, unless the user wants to keep their changes.
   *
   * @returns A promise that is done when it is open or the reason is known.
   */
  readAgain(): Promise<void> {
    return this.#loadBy(() => this.#backend.readFileAgain(false));
  }

  /**
   * Shows the file in another program.
   *
   * @returns A promise that is done when the program starts or the reason is known.
   */
  openOutside(): Promise<void> {
    return this.steps.run(() => this.#backend.openOutside());
  }

  /**
   * Makes one change. Nothing is saved yet.
   *
   * @param edit - Works out the change when all earlier ones are done.
   * @returns A promise that is done when it is changed or the reason is known.
   */
  edit(edit: () => Edit): Promise<void> {
    return this.#replaceBy(() => this.#backend.editFile(edit()));
  }

  /**
   * Makes one change like `edit`, for a field that says itself why its text is refused.
   *
   * @param edit - Works out the change when all earlier ones are done.
   * @returns The reason as a sentence for the user, or nothing if it is changed.
   */
  async tryEdit(edit: () => Edit): Promise<string | undefined> {
    let reason: string | undefined;
    await this.steps.run(async () => {
      try {
        this.file = await this.#backend.editFile(edit());
      } catch (error) {
        reason = describeFailure(error);
      }
    });
    return reason;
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
  load(file: File): void {
    this.file = file;
    this.readings++;
  }

  /**
   * Reads a file, if there is one.
   *
   * @param read - Reads it.
   * @returns A promise that is done when it is there or the reason is known.
   */
  #loadBy(read: () => Promise<File | null>): Promise<void> {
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
  #replaceBy(change: () => Promise<File | null>): Promise<void> {
    return this.steps.run(async () => {
      this.file = (await change()) ?? this.file;
    });
  }
}

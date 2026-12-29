import type { Backend } from "../backend/backend";
import { describeFailure } from "../backend/describe-failure";
import type { SettingsEdit } from "../backend/generated/SettingsEdit";
import type { SettingsFile } from "../backend/generated/SettingsFile";

/** The parts of the backend that open and change files. */
type FileBackend = Pick<
  Backend,
  "findSettings" | "chooseSettings" | "readSettingsAgain" | "openInEditor" | "editSettings" | "undoEdit" | "redoEdit"
>;

/** The settings file that is open, with the changes that are not saved yet. */
export class OpenFile {
  /** Opens and changes the files. */
  readonly #backend: FileBackend;

  /** The end of the last step. The next one waits for it, so that no change overtakes another. */
  #lastStep: Promise<void> = Promise.resolve();

  /** How many steps are running or waiting. */
  #steps = $state(0);

  /** The file. While there is none, nothing can be edited. */
  file = $state.raw<SettingsFile>();

  /** Why the last step failed, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without a file.
   *
   * @param backend - Opens and changes the files.
   */
  constructor(backend: FileBackend) {
    this.#backend = backend;
  }

  /**
   * Whether something is still going on.
   *
   * @returns True until the last step is over.
   */
  get isBusy(): boolean {
    return this.#steps > 0;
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
    return this.#replaceBy(() => this.#backend.findSettings());
  }

  /**
   * Lets the user choose a file. If they choose none, the one from before stays.
   *
   * @returns A promise that is done when it is open or the reason is known.
   */
  choose(): Promise<void> {
    return this.#replaceBy(() => this.#backend.chooseSettings());
  }

  /**
   * Reads the file again.
   *
   * @returns A promise that is done when it is open or the reason is known.
   */
  readAgain(): Promise<void> {
    return this.#replaceBy(() => this.#backend.readSettingsAgain());
  }

  /**
   * Opens the file in the program that Windows uses for it.
   *
   * @returns A promise that is done when the program starts or the reason is known.
   */
  openInEditor(): Promise<void> {
    return this.#run(() => this.#backend.openInEditor());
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
   * Shows another file, or another state of it, if there is one.
   *
   * @param open - Opens or changes it.
   * @returns A promise that is done when it is there or the reason is known.
   */
  #replaceBy(open: () => Promise<SettingsFile | null>): Promise<void> {
    return this.#run(async () => {
      this.file = (await open()) ?? this.file;
    });
  }

  /**
   * Runs a step after all earlier ones, and keeps the reason when it fails.
   *
   * @param step - The step.
   * @returns A promise that is done when the step is over.
   */
  #run(step: () => Promise<void>): Promise<void> {
    this.#steps++;
    this.#lastStep = this.#lastStep.then(async () => {
      this.failure = undefined;
      try {
        await step();
      } catch (error) {
        this.failure = describeFailure(error);
      } finally {
        this.#steps--;
      }
    });
    return this.#lastStep;
  }
}

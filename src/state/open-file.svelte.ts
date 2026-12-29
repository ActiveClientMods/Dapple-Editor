import type { Backend } from "../backend/backend";
import { describeFailure } from "../backend/describe-failure";
import type { SettingsFile } from "../backend/generated/SettingsFile";

/** The parts of the backend that open files. */
type FileBackend = Pick<Backend, "findSettings" | "chooseSettings" | "readSettingsAgain" | "openInEditor">;

/** The settings file that is open, and what went wrong with it last. */
export class OpenFile {
  /** Opens the files. */
  readonly #backend: FileBackend;

  /** The file. While there is none, nothing can be edited. */
  file = $state.raw<SettingsFile>();

  /** Why the last step failed, as a sentence for the user. */
  failure = $state<string>();

  /** Whether a step is running. Another one has to wait. */
  isBusy = $state(false);

  /**
   * Starts without a file.
   *
   * @param backend - Opens the files.
   */
  constructor(backend: FileBackend) {
    this.#backend = backend;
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
   * Shows another file if there is one.
   *
   * @param open - Opens it.
   * @returns A promise that is done when it is open or the reason is known.
   */
  #replaceBy(open: () => Promise<SettingsFile | null>): Promise<void> {
    return this.#run(async () => {
      this.file = (await open()) ?? this.file;
    });
  }

  /**
   * Runs one step, unless another one is running, and keeps the reason when it fails.
   *
   * @param step - The step.
   * @returns A promise that is done when the step is over.
   */
  async #run(step: () => Promise<void>): Promise<void> {
    if (this.isBusy) return;
    this.isBusy = true;
    this.failure = undefined;
    try {
      await step();
    } catch (error) {
      this.failure = describeFailure(error);
    } finally {
      this.isBusy = false;
    }
  }
}

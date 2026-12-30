import { describeFailure } from "../backend/describe-failure";
import type { OpenFile } from "./open-file.svelte";

/** Something that the Rust part works out about the file with its changes, such as what saving would do. */
export class AboutFile<Answer> {
  /** Works it out. */
  readonly #ask: () => Promise<Answer>;

  /** The file with the changes. */
  readonly #openFile: OpenFile;

  /** The answer. While a new one is worked out, the one from before stays. */
  answer = $state.raw<Answer>();

  /** Why nobody knows, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without knowing anything.
   *
   * @param openFile - The file with the changes.
   * @param ask - Works it out.
   */
  constructor(openFile: OpenFile, ask: () => Promise<Answer>) {
    this.#openFile = openFile;
    this.#ask = ask;
  }

  /**
   * Works it out for the file as it is now. In an effect, this happens again whenever the file changes.
   *
   * @returns A promise that is done when it is known.
   */
  async load(): Promise<void> {
    if (this.#openFile.file?.content.kind !== "editable") return;
    try {
      this.answer = await this.#openFile.steps.queue(this.#ask);
      this.failure = undefined;
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }
}

import { describeFailure } from "../backend/describe-failure";
import type { EditableFile, OpenFile } from "./open-file.svelte";

/** What it needs of the file with the changes. */
type ChangedFile = Pick<OpenFile<EditableFile, never>, "file" | "steps">;

/** Something that the Rust part works out about the file with its changes, such as what saving would do. */
export class AboutFile<Answer> {
  /** Works it out. */
  readonly #ask: () => Promise<Answer>;

  /** The file with the changes. */
  readonly #openFile: ChangedFile;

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
  constructor(openFile: ChangedFile, ask: () => Promise<Answer>) {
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

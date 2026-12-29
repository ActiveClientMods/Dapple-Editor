import type { Backend } from "../backend/backend";
import { describeFailure } from "../backend/describe-failure";
import type { Review } from "../backend/generated/Review";
import type { OpenFile } from "./open-file.svelte";

/** What saving would do now. */
export class SavePreview {
  /** Works it out. */
  readonly #backend: Pick<Backend, "reviewSettings">;

  /** The file with the changes. */
  readonly #openFile: OpenFile;

  /** Problems, warnings and lines. While they are worked out, those from before stay. */
  review = $state.raw<Review>();

  /** Why nobody knows, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without knowing anything.
   *
   * @param backend - Works it out.
   * @param openFile - The file with the changes.
   */
  constructor(backend: Pick<Backend, "reviewSettings">, openFile: OpenFile) {
    this.#backend = backend;
    this.#openFile = openFile;
  }

  /**
   * Works it out for the file as it is now. In an effect, this happens again whenever the file changes.
   *
   * @returns A promise that is done when it is known.
   */
  async load(): Promise<void> {
    if (this.#openFile.file?.content.kind !== "editable") return;
    try {
      this.review = await this.#openFile.steps.queue(() => this.#backend.reviewSettings());
      this.failure = undefined;
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }
}

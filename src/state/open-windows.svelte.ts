import type { Backend } from "../backend/backend";
import { describeFailure } from "../backend/describe-failure";
import type { OpenWindow } from "../backend/generated/OpenWindow";

/** The windows that komorebi arranges at the moment. */
export class OpenWindows {
  /** Knows them. */
  readonly #backend: Pick<Backend, "listWindows">;

  /** The windows. There are none until the first answer, and after a failure. */
  windows = $state.raw<readonly OpenWindow[]>();

  /** Why nobody knows, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without knowing any window.
   *
   * @param backend - Knows them.
   */
  constructor(backend: Pick<Backend, "listWindows">) {
    this.#backend = backend;
  }

  /**
   * Looks which windows are open now.
   *
   * @returns A promise that is done when they or the reason are known.
   */
  async look(): Promise<void> {
    try {
      this.windows = await this.#backend.listWindows();
      this.failure = undefined;
    } catch (error) {
      this.windows = undefined;
      this.failure = describeFailure(error);
    }
  }
}

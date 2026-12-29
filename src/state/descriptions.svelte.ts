import type { Backend } from "../backend/backend";
import { describeFailure } from "../backend/describe-failure";
import type { Setting } from "../backend/generated/Setting";

/** What the installed komorebi says about its settings. */
export class Descriptions {
  /** Asks komorebi. */
  readonly #backend: Pick<Backend, "describeSettings">;

  /** All settings. While there are none, the file can only be read. */
  settings = $state.raw<readonly Setting[]>();

  /** Why there are none, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without descriptions.
   *
   * @param backend - Asks komorebi.
   */
  constructor(backend: Pick<Backend, "describeSettings">) {
    this.#backend = backend;
  }

  /**
   * Asks komorebi for its settings.
   *
   * @returns A promise that is done when they are there or the reason is known.
   */
  async load(): Promise<void> {
    this.failure = undefined;
    try {
      this.settings = await this.#backend.describeSettings();
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }
}

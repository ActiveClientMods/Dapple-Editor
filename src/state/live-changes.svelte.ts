import type { Backend } from "../backend/backend";
import { describeFailure } from "../backend/describe-failure";

/** Lets komorebi show changes before they are saved. */
export class LiveChanges {
  /** Talks to komorebi. */
  readonly #backend: Pick<Backend, "showChanges">;

  /** Whether komorebi is working on the last changes. */
  #isBusy = false;

  /** How often something changed. */
  #changes = 0;

  /** Why komorebi doesn't show the changes, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without changes.
   *
   * @param backend - Talks to komorebi.
   */
  constructor(backend: Pick<Backend, "showChanges">) {
    this.#backend = backend;
  }

  /**
   * Shows the changes as they are now. Editing doesn't wait for this. If changes come faster than komorebi can
   * show them, only the newest ones count.
   *
   * @returns A promise that is done when komorebi shows them or the reason is known.
   */
  async show(): Promise<void> {
    this.#changes++;
    if (this.#isBusy) return;
    this.#isBusy = true;
    try {
      for (let shown = 0; shown !== this.#changes;) {
        shown = this.#changes;
        await this.#showNewest();
      }
    } finally {
      this.#isBusy = false;
    }
  }

  /** Shows the changes once. */
  async #showNewest(): Promise<void> {
    try {
      await this.#backend.showChanges();
      this.failure = undefined;
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }
}

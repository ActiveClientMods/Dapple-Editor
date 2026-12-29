import type { Backend } from "../backend/backend";
import { describeFailure } from "../backend/describe-failure";
import type { Desktop } from "../backend/generated/Desktop";

/** The monitors that are connected to this computer. */
export class ConnectedMonitors {
  /** Knows them. */
  readonly #backend: Pick<Backend, "describeDesktop">;

  /** What is connected. There is nothing until the first answer. */
  desktop = $state.raw<Desktop>();

  /** Why nobody knows, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without knowing any monitor.
   *
   * @param backend - Knows them.
   */
  constructor(backend: Pick<Backend, "describeDesktop">) {
    this.#backend = backend;
  }

  /**
   * Looks what is connected. If that fails, what was known before stays.
   *
   * @returns A promise that is done when it or the reason is known.
   */
  async look(): Promise<void> {
    try {
      this.desktop = await this.#backend.describeDesktop();
      this.failure = undefined;
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }
}

import type { Backend } from "../backend/backend";
import { describeFailure } from "../backend/describe-failure";
import type { Preferences } from "../backend/generated/Preferences";
import { Steps } from "./steps.svelte";

/** What counts until the Rust part has told what the user chose. */
const USUAL: Preferences = {
  appearance: "windows",
  theme: "plain",
  showsChanges: true,
  showsNames: true,
  startFile: "komorebi",
  keptBackups: 10,
};

/** What the user chose for Dapple itself. */
export class PreferenceState {
  /** Keeps the preferences and uses those that concern the whole window. */
  readonly #backend: Pick<Backend, "describeDapple" | "changePreferences">;

  /** Keeps one change from overtaking another. */
  readonly #steps = new Steps();

  /** What counts now. */
  chosen = $state.raw(USUAL);

  /** The version of the app. It is empty until it is known. */
  version = $state("");

  /** Why the preferences couldn't be read or remembered earlier, as a sentence for the user. */
  #problem = $state<string | null>(null);

  /**
   * Starts with the usual ones.
   *
   * @param backend - Keeps the preferences.
   */
  constructor(backend: Pick<Backend, "describeDapple" | "changePreferences">) {
    this.#backend = backend;
  }

  /**
   * What went wrong last.
   *
   * @returns A sentence for the user, or nothing if all is well.
   */
  get failure(): string | undefined {
    return this.#steps.failure ?? this.#problem ?? undefined;
  }

  /**
   * Asks what the user chose.
   *
   * @returns A promise that is done when it is known, or why it isn't.
   */
  async load(): Promise<void> {
    try {
      const { version, preferences, problem } = await this.#steps.queue(() => this.#backend.describeDapple());
      this.version = version;
      this.chosen = preferences;
      this.#problem = problem;
    } catch (error) {
      this.#problem = describeFailure(error);
    }
  }

  /**
   * Changes a part of the preferences. If that fails, the old ones count.
   *
   * @param part - What is different.
   * @returns A promise that is done when it is kept or the reason is known.
   */
  change(part: Partial<Preferences>): Promise<void> {
    return this.#steps.run(async () => {
      const before = this.chosen;
      this.chosen = { ...before, ...part };
      try {
        this.chosen = await this.#backend.changePreferences(this.chosen);
        this.#problem = null;
      } catch (error) {
        this.chosen = before;
        throw error;
      }
    });
  }
}

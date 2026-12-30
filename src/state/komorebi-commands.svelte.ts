import { SvelteMap } from "svelte/reactivity";
import { describeFailure } from "../backend/describe-failure";
import type { ArgumentInfo } from "../backend/generated/ArgumentInfo";
import type { CommandInfo } from "../backend/generated/CommandInfo";
import type { HotkeyBackend } from "../backend/hotkey-backend";

/** What the installed komorebi can do. */
export class KomorebiCommands {
  /** Asks komorebi. */
  readonly #backend: Pick<HotkeyBackend, "listCommands" | "describeCommand">;

  /** What each command needs that somebody asked for. */
  readonly #needs = new SvelteMap<string, readonly ArgumentInfo[]>();

  /** The questions that komorebi has been asked. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- nothing in the window depends on the questions
  readonly #asked = new Map<string, Promise<void>>();

  /** All commands. While nobody knows them, there are none. */
  all = $state.raw<readonly CommandInfo[]>([]);

  /** Why nobody knows them, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without knowing any.
   *
   * @param backend - Asks komorebi.
   */
  constructor(backend: Pick<HotkeyBackend, "listCommands" | "describeCommand">) {
    this.#backend = backend;
  }

  /**
   * Asks for all commands, unless they are known.
   *
   * @returns A promise that is done when they are known or the reason is.
   */
  async load(): Promise<void> {
    if (this.all.length > 0) return;
    try {
      this.all = await this.#backend.listCommands();
      this.failure = undefined;
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }

  /**
   * What a command needs, if somebody asked for it.
   *
   * @param name - Its name.
   * @returns What has to follow it, or nothing while nobody knows.
   */
  needsOf(name: string): readonly ArgumentInfo[] | undefined {
    return this.#needs.get(name);
  }

  /**
   * Asks what a command needs, unless it is known.
   *
   * @param name - Its name.
   * @returns What has to follow it. It is empty when nobody can tell.
   */
  async describe(name: string): Promise<readonly ArgumentInfo[]> {
    let question = this.#asked.get(name);
    if (!question) {
      question = this.#ask(name);
      this.#asked.set(name, question);
    }
    await question;
    return this.#needs.get(name) ?? [];
  }

  /**
   * Asks once. After a failure, the next time asks again.
   *
   * @param name - The name of the command.
   */
  async #ask(name: string): Promise<void> {
    try {
      this.#needs.set(name, await this.#backend.describeCommand(name));
      this.failure = undefined;
    } catch (error) {
      this.#asked.delete(name);
      this.failure = describeFailure(error);
    }
  }
}

import type { Backend } from "../backend/backend";
import { describeFailure } from "../backend/describe-failure";
import type { EarlierVersion } from "../backend/generated/EarlierVersion";
import type { OpenFile } from "./open-file.svelte";

/** The earlier versions of the open file. */
export class BackupList {
  /** Lists them. */
  readonly #backend: Pick<Backend, "listBackups">;

  /** The file. */
  readonly #openFile: OpenFile;

  /** The versions, the newest one first. While nobody knows them, there are none. */
  versions = $state.raw<readonly EarlierVersion[]>();

  /** Why nobody knows them, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without knowing any.
   *
   * @param backend - Lists them.
   * @param openFile - The file.
   */
  constructor(backend: Pick<Backend, "listBackups">, openFile: OpenFile) {
    this.#backend = backend;
    this.#openFile = openFile;
  }

  /**
   * Lists the versions. In an effect, this happens again whenever the file was saved or read.
   *
   * @returns A promise that is done when they are known.
   */
  async load(): Promise<void> {
    if (this.#openFile.readings === 0) return;
    try {
      this.versions = await this.#openFile.steps.queue(() => this.#backend.listBackups());
      this.failure = undefined;
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }
}

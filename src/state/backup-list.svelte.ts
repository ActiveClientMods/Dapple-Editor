import { describeFailure } from "../backend/describe-failure";
import type { EarlierVersion } from "../backend/generated/EarlierVersion";
import type { FileBackend } from "../backend/file-backend";
import type { OpenFile } from "./open-file.svelte";
import type { Saving } from "./saving.svelte";

/** Lists and deletes earlier versions. */
type VersionBackend = Pick<FileBackend<unknown, never, unknown>, "listBackups" | "deleteBackups">;

/** The file, and when it was read. */
type ReadFile = Pick<OpenFile, "readings" | "steps">;

/** The earlier versions of the open file. */
export class BackupList {
  /** Lists and deletes them. */
  readonly #backend: VersionBackend;

  /** The file. */
  readonly #openFile: ReadFile;

  /** Has to know which versions are gone. */
  readonly #saving: Pick<Saving, "forgetVersion">;

  /** The versions, the newest one first. While nobody knows them, there are none. */
  versions = $state.raw<readonly EarlierVersion[]>();

  /** Why nobody knows them or one can't be deleted, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without knowing any.
   *
   * @param backend - Lists and deletes them.
   * @param openFile - The file.
   * @param saving - Has to know which versions are gone.
   */
  constructor(backend: VersionBackend, openFile: ReadFile, saving: Pick<Saving, "forgetVersion">) {
    this.#backend = backend;
    this.#openFile = openFile;
    this.#saving = saving;
  }

  /**
   * Lists the versions. In an effect, this happens again whenever the file was saved or read.
   *
   * @returns A promise that is done when they are known.
   */
  async load(): Promise<void> {
    if (this.#openFile.readings === 0) return;
    this.failure = undefined;
    try {
      await this.#openFile.steps.queue(() => this.#list());
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }

  /**
   * Deletes versions for good, if the user agrees.
   *
   * @param version - The version. Without one, all are deleted.
   * @returns A promise that is done when they are gone or the reason is known.
   */
  async delete(version?: number): Promise<void> {
    this.failure = undefined;
    try {
      await this.#openFile.steps.queue(async () => {
        try {
          if (await this.#backend.deleteBackups(version)) this.#saving.forgetVersion(version);
        } finally {
          // Some can be gone even if one can't be deleted
          await this.#list();
        }
      });
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }

  /** Asks which versions there are. */
  async #list(): Promise<void> {
    this.versions = await this.#backend.listBackups();
  }
}

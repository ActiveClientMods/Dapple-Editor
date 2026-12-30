import { describeFailure } from "../backend/describe-failure";
import type { ProfileView } from "../backend/generated/ProfileView";
import type { ProfileBackend } from "../backend/profile-backend";
import type { OpenFile } from "./open-file.svelte";
import type { Saving } from "./saving.svelte";

/** The file, and when it was read. */
type ReadFile = Pick<OpenFile, "readings" | "steps">;

/** The settings files that are kept under a name. */
export class ProfileList {
  /** Lists and changes them. */
  readonly #backend: ProfileBackend;

  /** The settings file. */
  readonly #openFile: ReadFile;

  /** Shows the file after a profile was used. */
  readonly #saving: Pick<Saving, "replace">;

  /** The profiles in the order of their names. While nobody knows them, there are none. */
  profiles = $state.raw<readonly ProfileView[]>();

  /** Why nobody knows them or one can't be changed, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Starts without knowing any.
   *
   * @param backend - Lists and changes them.
   * @param openFile - The settings file.
   * @param saving - Shows the file after a profile was used.
   */
  constructor(backend: ProfileBackend, openFile: ReadFile, saving: Pick<Saving, "replace">) {
    this.#backend = backend;
    this.#openFile = openFile;
    this.#saving = saving;
  }

  /**
   * Lists the profiles. In an effect, this happens again whenever the file was saved or read.
   *
   * @returns A promise that is done when they are known or the reason is.
   */
  async load(): Promise<void> {
    if (this.#openFile.readings === 0) return;
    this.failure = undefined;
    await this.#keepReason(() => Promise.resolve());
  }

  /**
   * Keeps the settings file under a new name.
   *
   * @param name - The name.
   * @returns Why the name can't be used, or nothing if it is there now.
   */
  add(name: string): Promise<string | undefined> {
    return this.#nameIt(() => this.#backend.add(name));
  }

  /**
   * Gives a profile another name.
   *
   * @param name - The name of the profile.
   * @param newName - Its new name.
   * @returns Why the name can't be used, or nothing if it has it now.
   */
  rename(name: string, newName: string): Promise<string | undefined> {
    return this.#nameIt(() => this.#backend.rename(name, newName));
  }

  /**
   * Puts the settings file into a profile, if the user agrees.
   *
   * @param name - The name of the profile.
   * @returns A promise that is done when it is there or the reason is known.
   */
  update(name: string): Promise<void> {
    this.failure = undefined;
    return this.#keepReason(() => this.#backend.update(name));
  }

  /**
   * Deletes a profile for good, if the user agrees.
   *
   * @param name - The name of the profile.
   * @returns A promise that is done when it is gone or the reason is known.
   */
  delete(name: string): Promise<void> {
    this.failure = undefined;
    return this.#keepReason(() => this.#backend.delete(name));
  }

  /**
   * Replaces the settings file by a profile. The lower edge of the window tells how it ended.
   *
   * @param name - The name of the profile.
   * @returns A promise that is done when it is over.
   */
  use(name: string): Promise<void> {
    return this.#saving.replace(() => this.#backend.use(name));
  }

  /**
   * Opens the folder with the files.
   *
   * @returns A promise that is done when it is open or the reason is known.
   */
  async openFolder(): Promise<void> {
    this.failure = undefined;
    try {
      await this.#backend.openFolder();
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }

  /**
   * Does something with a name and lists the profiles again.
   *
   * @param step - What to do.
   * @returns Why it failed, for the field with the name.
   */
  async #nameIt(step: () => Promise<void>): Promise<string | undefined> {
    this.failure = undefined;
    try {
      await this.#openFile.steps.queue(step);
    } catch (error) {
      return describeFailure(error);
    }
    await this.load();
    return undefined;
  }

  /**
   * Does something, lists the profiles again and keeps the reason of a failure.
   *
   * @param step - What to do.
   */
  async #keepReason(step: () => Promise<unknown>): Promise<void> {
    try {
      await this.#openFile.steps.queue(async () => {
        try {
          await step();
        } finally {
          this.profiles = await this.#backend.list();
        }
      });
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }
}

import type { ComparedLine } from "../../../src/backend/generated/ComparedLine";
import type { ProfileView } from "../../../src/backend/generated/ProfileView";
import type { SaveOutcome } from "../../../src/backend/generated/SaveOutcome";
import type { SettingsFile } from "../../../src/backend/generated/SettingsFile";
import type { ProfileBackend } from "../../../src/backend/profile-backend";
import { isSame, type JsonObject } from "../../../src/settings/values";
import { fail } from "./fail";

/** The settings file, as far as profiles need it. */
interface PretendedFile {
  /** The settings as they were read last. */
  readonly saved: JsonObject;
  /**
   * Gives the pretended disk another content.
   *
   * @param settings - The new settings.
   * @param message - What to tell the user.
   * @returns How it ended.
   */
  write(settings: JsonObject, message: string): SaveOutcome<SettingsFile>;
}

/** Stands in for the profiles of the Rust part. It keeps them in memory and never asks. */
export class FakeProfileBackend implements ProfileBackend {
  /** The settings of each profile. A test can add some. */
  readonly kept = new Map<string, JsonObject>();

  /** The settings file. */
  readonly #file: PretendedFile;

  /** The name of the profile that was used last. */
  #last: string | undefined;

  /** How often the folder was opened. */
  timesOpened = 0;

  /**
   * Starts without profiles.
   *
   * @param file - The settings file.
   */
  constructor(file: PretendedFile) {
    this.#file = file;
  }

  /**
   * Lists the names in their order.
   *
   * @returns The profiles.
   */
  list(): Promise<ProfileView[]> {
    const names = [...this.kept.keys()].sort((one, other) => one.localeCompare(other));
    const used = names.find((name) => isSame(this.kept.get(name), this.#file.saved));
    return Promise.resolve(
      names.map((name) => ({
        name,
        usage: name === used ? "inUse" : used === undefined && name === this.#last ? "changed" : "other",
      })),
    );
  }

  /**
   * Shows a profile as one line.
   *
   * @param name - The name of the profile.
   * @returns The line.
   */
  compare(name: string): Promise<ComparedLine[][]> {
    return Promise.resolve([[{ kind: "added", number: 1, text: JSON.stringify(this.kept.get(name)) }]]);
  }

  /**
   * Keeps the settings from the pretended disk.
   *
   * @param name - The name.
   * @returns A promise that is done at once. It fails if the name is taken.
   */
  add(name: string): Promise<void> {
    if (this.kept.has(name)) return fail("There is already a profile with this name.");
    this.kept.set(name, this.#file.saved);
    this.#last = name;
    return Promise.resolve();
  }

  /**
   * Keeps the settings from the pretended disk in a profile that is there.
   *
   * @param name - The name of the profile.
   * @returns True, as nobody disagrees.
   */
  update(name: string): Promise<boolean> {
    this.kept.set(name, this.#file.saved);
    this.#last = name;
    return Promise.resolve(true);
  }

  /**
   * Gives a profile another name.
   *
   * @param name - The name of the profile.
   * @param newName - Its new name.
   * @returns A promise that is done at once. It fails if the name is taken.
   */
  rename(name: string, newName: string): Promise<void> {
    if (this.kept.has(newName)) return fail("There is already a profile with this name.");
    const settings = this.kept.get(name) ?? {};
    this.kept.delete(name);
    this.kept.set(newName, settings);
    if (this.#last === name) this.#last = newName;
    return Promise.resolve();
  }

  /**
   * Forgets a profile.
   *
   * @param name - The name of the profile.
   * @returns True, as nobody disagrees.
   */
  delete(name: string): Promise<boolean> {
    this.kept.delete(name);
    return Promise.resolve(true);
  }

  /**
   * Writes a profile to the pretended disk.
   *
   * @param name - The name of the profile.
   * @returns How it ended.
   */
  use(name: string): Promise<SaveOutcome<SettingsFile> | null> {
    this.#last = name;
    return Promise.resolve(this.#file.write(this.kept.get(name) ?? {}, `"${name}" is in use now.`));
  }

  /**
   * Counts how often it was called.
   *
   * @returns A promise that is done at once.
   */
  openFolder(): Promise<void> {
    this.timesOpened++;
    return Promise.resolve();
  }
}

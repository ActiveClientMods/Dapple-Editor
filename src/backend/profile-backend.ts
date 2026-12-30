import type { ComparedLine } from "./generated/ComparedLine";
import type { ProfileView } from "./generated/ProfileView";
import type { SaveOutcome } from "./generated/SaveOutcome";
import type { SettingsFile } from "./generated/SettingsFile";

/** What the window can do with profiles, which are settings files that are kept under a name. */
export interface ProfileBackend {
  /**
   * Lists the profiles in the order of their names.
   *
   * @returns The profiles, and what each has to do with the open file.
   */
  list(): Promise<ProfileView[]>;

  /**
   * Shows which lines of the settings file change when a profile is used.
   *
   * @param name - The name of the profile.
   * @returns The lines, in parts that belong together.
   */
  compare(name: string): Promise<ComparedLine[][]>;

  /**
   * Keeps the settings file under a new name, as it is on the disk.
   *
   * @param name - The name.
   * @returns A promise that is done when it is kept. It fails if the name isn't allowed.
   */
  add(name: string): Promise<void>;

  /**
   * Puts the settings file into a profile, as it is on the disk. It asks first.
   *
   * @param name - The name of the profile.
   * @returns Whether the user agreed.
   */
  update(name: string): Promise<boolean>;

  /**
   * Gives a profile another name.
   *
   * @param name - The name of the profile.
   * @param newName - Its new name.
   * @returns A promise that is done when it has it. It fails if the name isn't allowed.
   */
  rename(name: string, newName: string): Promise<void>;

  /**
   * Deletes a profile for good. It asks first.
   *
   * @param name - The name of the profile.
   * @returns Whether the user agreed.
   */
  delete(name: string): Promise<boolean>;

  /**
   * Replaces the settings file by a profile. If changes would be lost, it asks first.
   *
   * @param name - The name of the profile.
   * @returns How it ended, or nothing if the user keeps the changes.
   */
  use(name: string): Promise<SaveOutcome<SettingsFile> | null>;

  /**
   * Opens the folder with the files of the profiles.
   *
   * @returns A promise that is done when it is open.
   */
  openFolder(): Promise<void>;
}

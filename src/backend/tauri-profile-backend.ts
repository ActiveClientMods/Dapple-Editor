import { invoke } from "@tauri-apps/api/core";
import type { ComparedLine } from "./generated/ComparedLine";
import type { ProfileView } from "./generated/ProfileView";
import type { ProfileBackend } from "./profile-backend";
import type { SaveOutcome } from "./generated/SaveOutcome";
import type { SettingsFile } from "./generated/SettingsFile";

/** Asks the Rust part about profiles through Tauri. */
export class TauriProfileBackend implements ProfileBackend {
  /**
   * Lists the profiles in the order of their names.
   *
   * @returns The profiles, and what each has to do with the open file.
   */
  list(): Promise<ProfileView[]> {
    return invoke("list_profiles");
  }

  /**
   * Shows which lines of the settings file change when a profile is used.
   *
   * @param name - The name of the profile.
   * @returns The lines, in parts that belong together.
   */
  compare(name: string): Promise<ComparedLine[][]> {
    return invoke("compare_with_profile", { name });
  }

  /**
   * Keeps the settings file under a new name, as it is on the disk.
   *
   * @param name - The name.
   * @returns A promise that is done when it is kept. It fails if the name isn't allowed.
   */
  add(name: string): Promise<void> {
    return invoke("save_as_profile", { name });
  }

  /**
   * Puts the settings file into a profile, as it is on the disk. It asks first.
   *
   * @param name - The name of the profile.
   * @returns Whether the user agreed.
   */
  update(name: string): Promise<boolean> {
    return invoke("update_profile", { name });
  }

  /**
   * Gives a profile another name.
   *
   * @param name - The name of the profile.
   * @param newName - Its new name.
   * @returns A promise that is done when it has it. It fails if the name isn't allowed.
   */
  rename(name: string, newName: string): Promise<void> {
    return invoke("rename_profile", { name, newName });
  }

  /**
   * Deletes a profile for good. It asks first.
   *
   * @param name - The name of the profile.
   * @returns Whether the user agreed.
   */
  delete(name: string): Promise<boolean> {
    return invoke("delete_profile", { name });
  }

  /**
   * Replaces the settings file by a profile. If changes would be lost, it asks first.
   *
   * @param name - The name of the profile.
   * @returns How it ended, or nothing if the user keeps the changes.
   */
  use(name: string): Promise<SaveOutcome<SettingsFile> | null> {
    return invoke("use_profile", { name });
  }

  /**
   * Opens the folder with the files of the profiles.
   *
   * @returns A promise that is done when it is open.
   */
  openFolder(): Promise<void> {
    return invoke("open_profile_folder");
  }
}

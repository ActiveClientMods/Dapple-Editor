import type { Kind } from "../backend/generated/Kind";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import type { Setting } from "../backend/generated/Setting";
import type { SettingsEdit } from "../backend/generated/SettingsEdit";
import { completeEdit } from "../settings/complete-edit";
import { isSame, type SettingsPath, valueAt } from "../settings/values";
import type { OpenFile } from "./open-file.svelte";

/** Reads and changes single settings of the open file. */
export class Editor {
  /** The file. */
  readonly #openFile: OpenFile;

  /** The kind of the whole file. */
  readonly #kind: Kind;

  /** All settings that the installed komorebi knows. */
  readonly settings: readonly Setting[];

  /**
   * Edits a file.
   *
   * @param openFile - The file.
   * @param settings - All settings that the installed komorebi knows.
   */
  constructor(openFile: OpenFile, settings: readonly Setting[]) {
    this.#openFile = openFile;
    this.settings = settings;
    this.#kind = { kind: "group", settings: [...settings], refusesOthers: false };
  }

  /**
   * The whole file with all changes.
   *
   * @returns The settings. There are none while the file can't be edited.
   */
  get #current(): JsonValue {
    const content = this.#openFile.file?.content;
    return content?.kind === "editable" ? content.current : {};
  }

  /**
   * The whole file as it is on the disk.
   *
   * @returns The settings. There are none while the file can't be edited.
   */
  get #saved(): JsonValue {
    const content = this.#openFile.file?.content;
    return content?.kind === "editable" ? content.saved : {};
  }

  /**
   * Finds the value of a setting.
   *
   * @param path - The way to it.
   * @returns The value, or nothing if the file doesn't have it.
   */
  valueAt(path: SettingsPath): JsonValue | undefined {
    return valueAt(this.#current, path);
  }

  /**
   * Tells whether a setting differs from the one on the disk.
   *
   * @param path - The way to it.
   * @returns Whether saving would change it.
   */
  isChanged(path: SettingsPath): boolean {
    return !isSame(valueAt(this.#current, path), valueAt(this.#saved, path));
  }

  /**
   * Gives a setting a value. If its group isn't there yet, it is added with everything it needs.
   *
   * @param path - The way to it.
   * @param value - The value.
   */
  set(path: SettingsPath, value: JsonValue): void {
    this.#edit(() => completeEdit(this.#kind, this.#current, path, value));
  }

  /**
   * Adds an element at the end of a list.
   *
   * @param path - The way to the list.
   * @param value - The element.
   */
  add(path: SettingsPath, value: JsonValue): void {
    this.#edit(() => {
      const list = valueAt(this.#current, path);
      if (!Array.isArray(list)) return completeEdit(this.#kind, this.#current, path, [value]);
      return { kind: "insert", path: [...path, list.length], value };
    });
  }

  /**
   * Takes a setting out of the file. komorebi then uses its default.
   *
   * @param path - The way to it.
   */
  remove(path: SettingsPath): void {
    this.#edit(() => ({ kind: "remove", path: [...path] }));
  }

  /**
   * Makes a place as it is on the disk, with its comments.
   *
   * @param path - The way to it.
   */
  restore(path: SettingsPath): void {
    this.#edit(() => ({ kind: "restore", path: [...path] }));
  }

  /**
   * Makes a change. If it fails, the lower edge of the window says why.
   *
   * @param edit - Works out the change.
   */
  #edit(edit: () => SettingsEdit): void {
    void this.#openFile.edit(edit);
  }
}

import type { Backend } from "../../../src/backend/backend";
import type { Setting } from "../../../src/backend/generated/Setting";
import type { SettingsEdit } from "../../../src/backend/generated/SettingsEdit";
import type { SettingsFile } from "../../../src/backend/generated/SettingsFile";
import type { JsonValue } from "../../../src/backend/generated/serde_json/JsonValue";
import { type JsonObject, valueAt } from "../../../src/settings/values";

/** Stands in for the Rust part. It keeps the settings in memory and changes them as the real one does. */
export class FakeBackend implements Backend {
  /** The settings on the pretended disk. */
  readonly saved: JsonObject;

  /** The settings with all changes. */
  current: JsonObject;

  /** What the installed komorebi knows. */
  readonly #settings: readonly Setting[];

  /** The states before each change. */
  readonly #past: JsonObject[] = [];

  /** The states that were undone. */
  #future: JsonObject[] = [];

  /**
   * Starts with settings that have no changes.
   *
   * @param saved - The settings in the file.
   * @param settings - What the installed komorebi knows.
   */
  constructor(saved: JsonObject = {}, settings: readonly Setting[] = []) {
    this.saved = saved;
    this.current = saved;
    this.#settings = settings;
  }

  /**
   * Describes the file with all changes.
   *
   * @returns The file.
   */
  view(): SettingsFile {
    return {
      path: "C:\\a\\komorebi.json",
      text: JSON.stringify(this.current),
      content: {
        kind: "editable",
        current: this.current,
        saved: this.saved,
        canUndo: this.#past.length > 0,
        canRedo: this.#future.length > 0,
      },
    };
  }

  /**
   * Writes nothing.
   *
   * @returns A promise that is done at once.
   */
  writeLog(): Promise<void> {
    return Promise.resolve();
  }

  /**
   * Opens nothing.
   *
   * @returns A promise that is done at once.
   */
  openLog(): Promise<void> {
    return Promise.resolve();
  }

  /**
   * Finds the file.
   *
   * @returns The file.
   */
  findSettings(): Promise<SettingsFile | null> {
    return Promise.resolve(this.view());
  }

  /**
   * Chooses the same file.
   *
   * @returns The file.
   */
  chooseSettings(): Promise<SettingsFile | null> {
    return Promise.resolve(this.view());
  }

  /**
   * Reads nothing new and keeps the changes.
   *
   * @returns The file.
   */
  readSettingsAgain(): Promise<SettingsFile> {
    return Promise.resolve(this.view());
  }

  /**
   * Opens nothing.
   *
   * @returns A promise that is done at once.
   */
  openInEditor(): Promise<void> {
    return Promise.resolve();
  }

  /**
   * Describes the settings.
   *
   * @returns What it was given at the start.
   */
  describeSettings(): Promise<Setting[]> {
    return Promise.resolve([...this.#settings]);
  }

  /**
   * Makes a change that can be undone.
   *
   * @param edit - The change.
   * @returns The file with it.
   */
  editSettings(edit: SettingsEdit): Promise<SettingsFile> {
    this.#past.push(this.current);
    this.#future = [];
    this.current = structuredClone(this.current);
    change(this.current, edit);
    return Promise.resolve(this.view());
  }

  /**
   * Takes the last change back.
   *
   * @returns The file without it.
   */
  undoEdit(): Promise<SettingsFile> {
    const before = this.#past.pop();
    if (before) {
      this.#future.push(this.current);
      this.current = before;
    }
    return Promise.resolve(this.view());
  }

  /**
   * Brings the last undone change back.
   *
   * @returns The file with it.
   */
  redoEdit(): Promise<SettingsFile> {
    const after = this.#future.pop();
    if (after) {
      this.#past.push(this.current);
      this.current = after;
    }
    return Promise.resolve(this.view());
  }
}

/**
 * Changes one value in place.
 *
 * @param whole - All settings.
 * @param edit - The change. Everything around the value has to be there.
 * @throws An error if it is not.
 */
function change(whole: JsonObject, edit: SettingsEdit): void {
  const last = edit.path.at(-1);
  const around = valueAt(whole, edit.path.slice(0, -1)) as Record<string | number, JsonValue> | JsonValue[] | undefined;
  if (last === undefined || around === undefined) throw new Error("There is nothing at this path.");
  if (Array.isArray(around) && typeof last === "number") {
    if (edit.kind === "remove") around.splice(last, 1);
    else around.splice(last, edit.kind === "set" ? 1 : 0, edit.value);
  } else if (!Array.isArray(around)) {
    if (edit.kind === "remove") Reflect.deleteProperty(around, last);
    else around[last] = edit.value;
  }
}

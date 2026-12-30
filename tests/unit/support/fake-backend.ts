import type { Backend } from "../../../src/backend/backend";
import type { AboutDapple } from "../../../src/backend/generated/AboutDapple";
import type { ComparedLine } from "../../../src/backend/generated/ComparedLine";
import type { Desktop } from "../../../src/backend/generated/Desktop";
import type { EarlierVersion } from "../../../src/backend/generated/EarlierVersion";
import type { FileCheck } from "../../../src/backend/generated/FileCheck";
import type { FileOnDisk } from "../../../src/backend/generated/FileOnDisk";
import type { FoundProblem } from "../../../src/backend/generated/FoundProblem";
import type { OpenWindow } from "../../../src/backend/generated/OpenWindow";
import type { Preferences } from "../../../src/backend/generated/Preferences";
import type { Reapplied } from "../../../src/backend/generated/Reapplied";
import type { Review } from "../../../src/backend/generated/Review";
import type { SaveOutcome } from "../../../src/backend/generated/SaveOutcome";
import type { Setting } from "../../../src/backend/generated/Setting";
import type { SettingChange } from "../../../src/backend/generated/SettingChange";
import type { SettingsEdit } from "../../../src/backend/generated/SettingsEdit";
import type { SettingsFile } from "../../../src/backend/generated/SettingsFile";
import type { JsonValue } from "../../../src/backend/generated/serde_json/JsonValue";
import { isSame, type JsonObject, valueAt } from "../../../src/settings/values";
import { fail } from "./fail";
import { FakeHotkeyBackend } from "./fake-hotkey-backend";
import { FakeProfileBackend } from "./fake-profile-backend";
import { findChanges } from "./find-changes";

/** Stands in for the Rust part. It keeps the settings in memory and changes them as the real one does. */
export class FakeBackend implements Backend {
  /** The script with the hotkeys. */
  readonly hotkeys = new FakeHotkeyBackend();

  /** The settings that are kept under a name. */
  readonly profiles = new FakeProfileBackend(this);

  /** The settings on the pretended disk. A test can change them like another program. Without any, the file is gone. */
  disk: JsonObject | undefined;

  /** The settings as they were read last. */
  saved: JsonObject;

  /** What the review finds. */
  problems: FoundProblem[] = [];

  /** What a check of the whole file finds. */
  check: FileCheck = { version: "0.1.41", findings: [] };

  /** What is connected. A test can plug something in or out. */
  desktop: Desktop = { monitors: [], isCertain: true, unmeasuredVersion: null };

  /** The open windows. A test can open some. Without any list, komorebi isn't running. */
  windows: OpenWindow[] | undefined = [];

  /** What the user chose for Dapple itself. */
  preferences: Preferences = {
    appearance: "windows",
    theme: "plain",
    showsChanges: true,
    showsNames: true,
    startFile: "komorebi",
    keptBackups: 10,
  };

  /** The settings that komorebi was asked to show, the newest ones last. */
  readonly shown: JsonObject[] = [];

  /** The settings with all changes. */
  current: JsonObject;

  /** The versions from before each save, the oldest one first. Their positions are their ids. A deleted one leaves a gap. */
  readonly versions: (JsonObject | undefined)[] = [];

  /** What the installed komorebi knows. */
  readonly #settings: readonly Setting[];

  /** The states before each change. */
  #past: JsonObject[] = [];

  /** The states that were undone. */
  #future: JsonObject[] = [];

  /**
   * Starts with settings that have no changes.
   *
   * @param saved - The settings in the file.
   * @param settings - What the installed komorebi knows.
   */
  constructor(saved: JsonObject = {}, settings: readonly Setting[] = []) {
    this.disk = saved;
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
        changes: findChanges(this.saved, this.current),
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
   * Describes the pretended app.
   *
   * @returns An invented version and the preferences.
   */
  describeDapple(): Promise<AboutDapple> {
    return Promise.resolve({ version: "1.2.3", preferences: this.preferences, problem: null });
  }

  /**
   * Keeps other preferences.
   *
   * @param preferences - All of them.
   * @returns The same.
   */
  changePreferences(preferences: Preferences): Promise<Preferences> {
    this.preferences = preferences;
    return Promise.resolve(preferences);
  }

  /**
   * Finds the file.
   *
   * @returns The file.
   */
  findFile(): Promise<SettingsFile | null> {
    return Promise.resolve(this.view());
  }

  /**
   * Chooses the same file.
   *
   * @returns The file.
   */
  chooseFile(): Promise<SettingsFile | null> {
    return Promise.resolve(this.view());
  }

  /**
   * Reads the pretended disk. It never asks.
   *
   * @returns The file without changes.
   * @throws An error if the file is gone.
   */
  readFileAgain(): Promise<SettingsFile | null> {
    this.#load();
    return Promise.resolve(this.view());
  }

  /**
   * Opens nothing.
   *
   * @returns A promise that is done at once.
   */
  openOutside(): Promise<void> {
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
   * Lists the pretended monitors.
   *
   * @returns The monitors.
   */
  describeDesktop(): Promise<Desktop> {
    return Promise.resolve(this.desktop);
  }

  /**
   * Lists the pretended windows.
   *
   * @returns The windows.
   */
  listWindows(): Promise<OpenWindow[]> {
    return this.windows ? Promise.resolve(this.windows) : fail("komorebi isn't running.");
  }

  /**
   * Makes a change that can be undone.
   *
   * @param edit - The change.
   * @returns The file with it.
   */
  editFile(edit: SettingsEdit): Promise<SettingsFile> {
    this.#past.push(this.current);
    this.#future = [];
    this.current = structuredClone(this.current);
    change(this.current, edit, this.saved);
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

  /**
   * Shows the problems, and each changed value as one line.
   *
   * @returns The review.
   */
  reviewSettings(): Promise<Review> {
    const added = findChanges(this.saved, this.current).map(({ after }, index) => ({
      kind: "added" as const,
      number: index + 1,
      text: JSON.stringify(after),
    }));
    return Promise.resolve({ problems: this.problems, keptUntilRestart: [], lines: added.length > 0 ? [added] : [] });
  }

  /**
   * Checks nothing.
   *
   * @returns What a test wants it to find.
   */
  checkSettings(): Promise<FileCheck> {
    return Promise.resolve(this.check);
  }

  /**
   * Remembers what komorebi shows now.
   *
   * @returns A promise that is done at once.
   */
  showChanges(): Promise<void> {
    this.shown.push(this.preferences.showsChanges ? this.current : this.saved);
    return Promise.resolve();
  }

  /**
   * Writes the changes to the pretended disk, unless something is wrong.
   *
   * @returns How it ended.
   */
  saveFile(): Promise<SaveOutcome<SettingsFile>> {
    if (this.problems.some(({ isNew }) => isNew)) return Promise.resolve({ kind: "hasProblems" });
    if (!isSame(this.disk, this.saved)) return Promise.resolve({ kind: "changedOnDisk" });
    return Promise.resolve(this.write(this.current, "Saved."));
  }

  /**
   * Lists the versions from before each save.
   *
   * @returns The versions, the newest one first.
   */
  listBackups(): Promise<EarlierVersion[]> {
    const versions = this.versions.flatMap((version, id) => (version ? [{ id, isFirst: id === 0 }] : []));
    return Promise.resolve(versions.toReversed());
  }

  /**
   * Shows a version as one line.
   *
   * @param id - The version.
   * @returns The line.
   */
  compareWithBackup(id: number): Promise<ComparedLine[][]> {
    return Promise.resolve([[{ kind: "added", number: 1, text: JSON.stringify(this.versions[id]) }]]);
  }

  /**
   * Forgets versions. It never asks.
   *
   * @param id - The version. Without one, it forgets all.
   * @returns True, as nobody disagrees.
   */
  deleteBackups(id?: number): Promise<boolean> {
    if (id === undefined) this.versions.fill(undefined);
    else this.versions[id] = undefined;
    return Promise.resolve(true);
  }

  /**
   * Writes a version to the pretended disk. It never asks.
   *
   * @param id - The version.
   * @returns How it ended.
   */
  restoreBackup(id: number): Promise<SaveOutcome<SettingsFile> | null> {
    if (!isSame(this.disk, this.saved)) return Promise.resolve({ kind: "changedOnDisk" });
    return Promise.resolve(this.write(this.versions[id] ?? {}, "Restored."));
  }

  /**
   * Compares the pretended disk with what was read last.
   *
   * @returns The result.
   */
  compareWithDisk(): Promise<FileOnDisk> {
    if (!this.disk) return Promise.resolve("missing");
    return Promise.resolve(isSame(this.disk, this.saved) ? "same" : "changed");
  }

  /**
   * Reads the pretended disk and makes the changes again where the old value is still there.
   *
   * @returns The file and the changes that don't fit.
   */
  reapplyChanges(): Promise<Reapplied<SettingsFile, SettingChange>> {
    const changes = findChanges(this.saved, this.current);
    this.#load();
    const fits = changes.map(({ path, before }) => isSame(valueAt(this.saved, path), before ?? undefined));
    this.current = structuredClone(this.saved);
    for (const [index, { path, after }] of changes.entries()) {
      if (!fits[index]) continue;
      change(this.current, after === null ? { kind: "remove", path } : { kind: "set", path, value: after }, this.saved);
    }
    return Promise.resolve({ file: this.view(), lost: changes.filter((_, index) => !fits[index]) });
  }

  /**
   * Writes to the pretended disk and keeps the version from before.
   *
   * @param settings - The new settings.
   * @param message - What to tell the user.
   * @returns How it ended.
   */
  write(settings: JsonObject, message: string): SaveOutcome<SettingsFile> {
    const previous = this.versions.push(this.saved) - 1;
    this.disk = settings;
    this.#load();
    return { kind: "saved", file: this.view(), messages: [message], previous };
  }

  /**
   * Reads the pretended disk.
   *
   * @throws An error if the file is gone.
   */
  #load(): void {
    if (!this.disk) throw new Error("The file is gone.");
    this.saved = this.disk;
    this.current = this.disk;
    this.#past = [];
    this.#future = [];
  }
}

/**
 * Changes one value in place.
 *
 * @param whole - All settings.
 * @param edit - The change. Everything around the value has to be there.
 * @param saved - What to restore from.
 * @throws An error if it is not.
 */
function change(whole: JsonObject, edit: SettingsEdit, saved: JsonObject): void {
  if (edit.kind === "restore") {
    const { path } = edit;
    const value = valueAt(saved, path);
    change(whole, value === undefined ? { kind: "remove", path } : { kind: "set", path, value }, saved);
    return;
  }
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

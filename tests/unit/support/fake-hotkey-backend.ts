import type { ArgumentInfo } from "../../../src/backend/generated/ArgumentInfo";
import type { BrokenName } from "../../../src/backend/generated/BrokenName";
import type { BrokenView } from "../../../src/backend/generated/BrokenView";
import type { CommandInfo } from "../../../src/backend/generated/CommandInfo";
import type { ComparedLine } from "../../../src/backend/generated/ComparedLine";
import type { EarlierVersion } from "../../../src/backend/generated/EarlierVersion";
import type { FileOnDisk } from "../../../src/backend/generated/FileOnDisk";
import type { HotkeyAction } from "../../../src/backend/generated/HotkeyAction";
import type { HotkeyContent } from "../../../src/backend/generated/HotkeyContent";
import type { HotkeyEdit } from "../../../src/backend/generated/HotkeyEdit";
import type { HotkeyFile } from "../../../src/backend/generated/HotkeyFile";
import type { HotkeyGroup } from "../../../src/backend/generated/HotkeyGroup";
import type { HotkeyProgram } from "../../../src/backend/generated/HotkeyProgram";
import type { Reapplied } from "../../../src/backend/generated/Reapplied";
import type { SaveOutcome } from "../../../src/backend/generated/SaveOutcome";
import type { HotkeyBackend } from "../../../src/backend/hotkey-backend";
import { fail } from "./fail";

/** A hotkey in the memory. Its keys are written as people read them. */
export interface FakeHotkey {
  /** The keys. */
  readonly keys: string;
  /** What it does. */
  readonly action: HotkeyAction;
  /** The heading above it. */
  readonly title?: string;
  /** When it works. */
  readonly condition?: string;
}

/** Stands in for the Rust part with the script. It keeps the hotkeys in memory and changes them. */
export class FakeHotkeyBackend implements HotkeyBackend {
  /** The script on the pretended disk. Without one, none is found. */
  disk: readonly FakeHotkey[] | undefined = [
    { keys: "Alt + H", action: { kind: "command", command: "focus left" }, title: "Focus" },
    { keys: "Alt + O", action: { kind: "code", code: "Reload" }, title: "Focus" },
    { keys: "Esc", action: { kind: "function" }, condition: "isResizing" },
  ];

  /** The program that the file is for. */
  program: HotkeyProgram = "autoHotkey";

  /** Why the script can't be edited, if it can't. */
  mistake: Extract<HotkeyContent, { kind: "broken" }> | undefined;

  /** The lines that the program can't read. Only a correction to the right text is possible, or none. */
  broken: readonly BrokenView[] = [];

  /** The keys that somebody presses. Without them, the recording goes on until it is stopped. */
  pressed: string | undefined = "Win + K";

  /** What komorebi can do. */
  commands: Record<string, ArgumentInfo[]> = {
    focus: [
      { name: "OPERATION_DIRECTION", description: "", values: ["left", "right", "up", "down"], isOptional: false },
    ],
    "focus-workspace": [{ name: "TARGET", description: "The workspace", values: [], isOptional: false }],
    "toggle-float": [],
  };

  /** The script as it was read last. */
  #saved: readonly FakeHotkey[] = [];

  /** The script with all changes. */
  #current: readonly FakeHotkey[] = [];

  /** The states before each change. */
  #past: (readonly FakeHotkey[])[] = [];

  /** The states that were undone. */
  #future: (readonly FakeHotkey[])[] = [];

  /** The versions from before each save, the oldest one first. */
  readonly #versions: (readonly FakeHotkey[])[] = [];

  /** Ends a recording. */
  #stop: (() => void) | undefined;

  /**
   * The script with all changes.
   *
   * @returns The hotkeys.
   */
  get current(): readonly FakeHotkey[] {
    return this.#current;
  }

  /**
   * Finds the script.
   *
   * @returns The script, or nothing if the disk has none.
   */
  findFile(): Promise<HotkeyFile | null> {
    if (!this.disk) return Promise.resolve(null);
    return this.readFileAgain();
  }

  /**
   * Chooses the same script.
   *
   * @returns The script.
   */
  chooseFile(): Promise<HotkeyFile | null> {
    return this.findFile();
  }

  /**
   * Reads the pretended disk. It never asks.
   *
   * @returns The script without changes.
   */
  readFileAgain(): Promise<HotkeyFile | null> {
    this.#saved = this.disk ?? [];
    this.#current = this.#saved;
    this.#past = [];
    this.#future = [];
    return Promise.resolve(this.#view());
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
   * Makes a change that can be undone. Keys that another hotkey has are refused.
   *
   * @param edit - The change.
   * @returns The script with it.
   */
  editFile(edit: HotkeyEdit): Promise<HotkeyFile> {
    if (edit.kind === "correct") return this.#correct(edit.broken, edit.text);
    const next = [...this.#current];
    const index = edit.kind === "add" ? (edit.after?.index ?? -1) : edit.hotkey.index;
    const old = next[index];
    if ((edit.kind === "add" || edit.kind === "setKeys") && next.some(({ keys }) => keys === edit.keys)) {
      return fail(`${edit.keys} already belongs to another hotkey.`);
    }
    if (edit.kind === "add") next.splice(index + 1, 0, { ...old, keys: edit.keys, action: edit.action });
    else if (edit.kind === "remove") next.splice(index, 1);
    else if (old && edit.kind === "setKeys") next[index] = { ...old, keys: edit.keys };
    else if (old && edit.kind === "setAction") next[index] = { ...old, action: edit.action };
    this.#past.push(this.#current);
    this.#future = [];
    this.#current = next;
    return Promise.resolve(this.#view());
  }

  /**
   * Corrects a line that can't be read, or removes it.
   *
   * @param name - The line.
   * @param text - Its new text.
   * @returns The script with it, unless the new text is the wrong one.
   */
  #correct(name: BrokenName, text: string): Promise<HotkeyFile> {
    const part = this.broken.find((one) => one.name.text === name.text);
    if (text && text !== part?.suggestion) return fail("whkd still can't read this.");
    this.broken = this.broken.filter((one) => one !== part);
    if (text) this.#current = [...this.#current, { keys: text, action: { kind: "code", code: "dir" } }];
    return Promise.resolve(this.#view());
  }

  /**
   * Takes the last change back.
   *
   * @returns The script without it.
   */
  undoEdit(): Promise<HotkeyFile> {
    this.#future.push(this.#current);
    this.#current = this.#past.pop() ?? this.#current;
    return Promise.resolve(this.#view());
  }

  /**
   * Brings the last undone change back.
   *
   * @returns The script with it.
   */
  redoEdit(): Promise<HotkeyFile> {
    this.#past.push(this.#current);
    this.#current = this.#future.pop() ?? this.#current;
    return Promise.resolve(this.#view());
  }

  /**
   * Shows each changed hotkey as one line.
   *
   * @returns The lines.
   */
  reviewHotkeys(): Promise<ComparedLine[][]> {
    const lines = this.#changes().map((text, index) => ({ kind: "added" as const, number: index + 1, text }));
    return Promise.resolve([lines]);
  }

  /**
   * Writes the changes to the pretended disk, unless another program changed it.
   *
   * @returns How it ended.
   */
  async saveFile(): Promise<SaveOutcome<HotkeyFile>> {
    if (this.disk !== this.#saved) return { kind: "changedOnDisk" };
    return this.#write(this.#current, "Saved. AutoHotkey uses the new hotkeys.");
  }

  /**
   * Compares the pretended disk with what was read last.
   *
   * @returns The result.
   */
  compareWithDisk(): Promise<FileOnDisk> {
    if (!this.disk) return Promise.resolve("missing");
    return Promise.resolve(this.disk === this.#saved ? "same" : "changed");
  }

  /**
   * Reads the pretended disk and gives all changes up.
   *
   * @returns The script and the keys of the lost changes.
   */
  async reapplyChanges(): Promise<Reapplied<HotkeyFile, string>> {
    const lost = this.#changes();
    await this.readFileAgain();
    return { file: this.#view(), lost };
  }

  /**
   * Lists the versions from before each save.
   *
   * @returns The versions, the newest one first.
   */
  listBackups(): Promise<EarlierVersion[]> {
    return Promise.resolve(this.#versions.map((_, id) => ({ id, isFirst: id === 0 })).toReversed());
  }

  /**
   * Shows the keys of a version as one line.
   *
   * @param id - The version.
   * @returns The line.
   */
  compareWithBackup(id: number): Promise<ComparedLine[][]> {
    const text = (this.#versions[id] ?? []).map(({ keys }) => keys).join();
    return Promise.resolve([[{ kind: "added", number: 1, text }]]);
  }

  /**
   * Forgets all versions. It never asks.
   *
   * @returns True, as nobody disagrees.
   */
  deleteBackups(): Promise<boolean> {
    this.#versions.length = 0;
    return Promise.resolve(true);
  }

  /**
   * Writes a version to the pretended disk. It never asks.
   *
   * @param id - The version.
   * @returns How it ended.
   */
  restoreBackup(id: number): Promise<SaveOutcome<HotkeyFile> | null> {
    return this.#write(this.#versions[id] ?? [], "Restored.");
  }

  /**
   * Pretends that somebody presses keys.
   *
   * @returns The keys, or nothing if the recording was stopped.
   */
  recordKeys(): Promise<string | null> {
    if (this.pressed !== undefined) return Promise.resolve(this.pressed);
    return new Promise((resolve) => {
      this.#stop = () => {
        resolve(null);
      };
    });
  }

  /**
   * Ends the recording.
   *
   * @returns A promise that is done at once.
   */
  stopRecording(): Promise<void> {
    this.#stop?.();
    return Promise.resolve();
  }

  /**
   * Lists the pretended commands.
   *
   * @returns The commands.
   */
  listCommands(): Promise<CommandInfo[]> {
    return Promise.resolve(Object.keys(this.commands).map((name) => ({ name, description: `Does ${name}` })));
  }

  /**
   * Describes a pretended command.
   *
   * @param name - Its name.
   * @returns What it needs.
   */
  describeCommand(name: string): Promise<ArgumentInfo[]> {
    return Promise.resolve(this.commands[name] ?? []);
  }

  /**
   * Writes to the pretended disk and keeps the version from before.
   *
   * @param next - The new hotkeys.
   * @param message - What to tell the user.
   * @returns How it ended.
   */
  async #write(next: readonly FakeHotkey[], message: string): Promise<SaveOutcome<HotkeyFile>> {
    const previous = this.#versions.push(this.#saved) - 1;
    this.disk = next;
    await this.readFileAgain();
    return { kind: "saved", file: this.#view(), messages: [message], previous };
  }

  /**
   * Finds what differs from the disk. A changed hotkey is one that wasn't there in this form.
   *
   * @returns The keys. If one was only removed, its old ones.
   */
  #changes(): string[] {
    const added = this.#current.filter((one) => !this.#saved.includes(one));
    const removed = this.#saved.filter((one) => !this.#current.includes(one));
    return (added.length > 0 ? added : removed).map(({ keys }) => keys);
  }

  /**
   * Describes the script with all changes.
   *
   * @returns The script.
   */
  #view(): HotkeyFile {
    const groups: HotkeyGroup[] = [];
    for (const [index, { keys, action, title = null, condition = null }] of this.#current.entries()) {
      let group = groups.at(-1);
      if (group?.title !== title || group.condition !== condition) {
        group = { title, condition, hotkeys: [] };
        groups.push(group);
      }
      group.hotkeys.push({
        name: { index, keys },
        words: keys.split(" + "),
        text: keys,
        action,
        note: null,
        isChanged: !this.#saved.some((one) => one === this.#current[index]),
        takesCharacter: /^[A-Z]$/.test(keys) && condition === null,
      });
    }
    const canUndo = this.#past.length > 0;
    const canRedo = this.#future.length > 0;
    return {
      path: this.program === "whkd" ? "C:\\a\\whkdrc" : "C:\\a\\komorebi.ahk",
      program: this.program,
      text: this.#current.map(({ keys }) => `${keys}::`).join("\n"),
      content: this.mistake ?? {
        kind: "editable",
        groups,
        broken: [...this.broken],
        changes: this.#changes(),
        canUndo,
        canRedo,
      },
    };
  }
}

import type { HotkeyEdit } from "../backend/generated/HotkeyEdit";
import type { HotkeyFile } from "../backend/generated/HotkeyFile";
import type { HotkeyProgram } from "../backend/generated/HotkeyProgram";
import type { HotkeyBackend } from "../backend/hotkey-backend";
import { KomorebiCommands } from "./komorebi-commands.svelte";
import { OpenFile } from "./open-file.svelte";
import { Saving } from "./saving.svelte";

/** Everything about the hotkeys: their file, its changes, and what they can do. */
export class Hotkeys {
  /** The Rust part. */
  readonly backend: HotkeyBackend;

  /** The file that is open. */
  readonly script: OpenFile<HotkeyFile, HotkeyEdit>;

  /** Saves the file and compares it with the disk. */
  readonly saving: Saving<HotkeyFile>;

  /** The commands of komorebi. */
  readonly commands: KomorebiCommands;

  /** Whether the file was looked for. Before that, nobody knows whether there is one. */
  isKnown = $state(false);

  /**
   * Starts without a file.
   *
   * @param backend - The Rust part.
   */
  constructor(backend: HotkeyBackend) {
    this.backend = backend;
    this.script = new OpenFile<HotkeyFile, HotkeyEdit>(backend);
    this.saving = new Saving<HotkeyFile>(backend, this.script);
    this.commands = new KomorebiCommands(backend);
  }

  /**
   * The program that the open file is for.
   *
   * @returns The program. Without a file it doesn't matter which.
   */
  get program(): HotkeyProgram {
    return this.script.file?.program ?? "autoHotkey";
  }

  /**
   * Looks for the file and asks for the commands when somebody wants to see the hotkeys for the first time.
   *
   * @returns A promise that is done when both are known or the reasons are.
   */
  async open(): Promise<void> {
    await Promise.all([this.#find(), this.commands.load()]);
  }

  /** Looks for the file once. */
  async #find(): Promise<void> {
    if (this.isKnown) return;
    await this.script.find();
    this.isKnown = true;
  }
}

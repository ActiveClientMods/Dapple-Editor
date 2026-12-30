import type { HotkeyProgram } from "../backend/generated/HotkeyProgram";
import type { Splitter } from "../settings/json-tokens";
import { toScriptTokens } from "./script-tokens";
import { toWhkdrcTokens } from "./whkdrc-tokens";

/** What differs between the programs that run hotkeys, as far as the window shows it. */
export interface ProgramInfo {
  /** Says whose hotkeys these are. */
  readonly summary: string;
  /** A piece of code that shows how it is written. */
  readonly example: string;
  /** Whether a hotkey can do something else for each program. */
  readonly hasPerProgram: boolean;
  /** Finds the pieces of its file that differ in colour. */
  readonly split: Splitter;
}

/** The programs that run hotkeys. */
export const PROGRAMS: Readonly<Record<HotkeyProgram, ProgramInfo>> = {
  autoHotkey: {
    summary: "The keys in your AutoHotkey script. Dapple changes only the ones you edit.",
    example: 'Run("notepad.exe")',
    hasPerProgram: false,
    split: toScriptTokens,
  },
  whkd: {
    summary: "The keys in your file for whkd. Dapple changes only the ones you edit.",
    example: "notepad.exe",
    hasPerProgram: true,
    split: toWhkdrcTokens,
  },
};

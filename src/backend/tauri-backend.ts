import { invoke } from "@tauri-apps/api/core";
import type { Backend } from "./backend";
import type { WindowEntry } from "./generated/WindowEntry";

/** Talks to the Rust part through Tauri. */
export class TauriBackend implements Backend {
  /**
   * Writes an entry to the log file.
   *
   * @param entry - The entry.
   * @returns A promise that is done when it is written.
   */
  writeLog(entry: WindowEntry): Promise<void> {
    return invoke("write_log", { entry });
  }

  /**
   * Opens the log file in the program that Windows uses for it.
   *
   * @returns A promise that is done when the program starts.
   */
  openLog(): Promise<void> {
    return invoke("open_log");
  }
}

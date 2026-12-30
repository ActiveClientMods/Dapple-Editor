/**
 * Starts the app for development. It gets invented settings, invented hotkeys, and stand-ins for `komorebic`
 * and AutoHotkey, so nothing touches the files and programs of this computer.
 *
 * @packageDocumentation
 */
import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";

/** The folder of the repository. */
const ROOT = resolve(import.meta.dir, "..");

/** The folder with the invented settings. Changes stay there until someone deletes them. */
const SETTINGS = resolve(ROOT, "target/dev");

/**
 * Runs a program until it ends, and ends with it if it fails.
 *
 * @param command - The program and its arguments.
 */
async function run(...command: string[]): Promise<void> {
  const env = { ...process.env, KOMOREBI_CONFIG_HOME: SETTINGS, DAPPLE_INVENTED_SETTINGS: SETTINGS };
  const code = await Bun.spawn(command, { cwd: ROOT, env, stdio: ["inherit", "inherit", "inherit"] }).exited;
  if (code !== 0) process.exit(code);
}

mkdirSync(SETTINGS, { recursive: true });
for (const [sample, name] of [
  ["komorebi.json", "komorebi.json"],
  ["hotkeys.ahk", "komorebi.ahk"],
  ["whkdrc", "whkdrc"],
] as const) {
  const file = resolve(SETTINGS, name);
  if (!existsSync(file)) copyFileSync(resolve(ROOT, "tests/fixtures", sample), file);
}

// A build for development only uses the programs next to it, and no installed ones
await run("cargo", "build", "--package", "test-komorebic", "--package", "test-autohotkey");
// Another name keeps backups, preferences and the log away from those of an installed Dapple
await run("bun", "--bun", "tauri", "dev", "--config", "src-tauri/tauri.dev.conf.json");

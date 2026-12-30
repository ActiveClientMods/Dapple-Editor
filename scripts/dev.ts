/**
 * Starts the app for development. It gets invented settings and a stand-in for `komorebic`, so
 * nothing touches the settings and the komorebi of this computer.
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
const file = resolve(SETTINGS, "komorebi.json");
if (!existsSync(file)) copyFileSync(resolve(ROOT, "tests/fixtures/komorebi.json"), file);

// Windows looks next to the app first, so the app finds this one and not an installed one
await run("cargo", "build", "--package", "test-komorebic");
// Another name keeps backups, preferences and the log away from those of an installed Dapple
await run("bun", "--bun", "tauri", "dev", "--config", "src-tauri/tauri.dev.conf.json");

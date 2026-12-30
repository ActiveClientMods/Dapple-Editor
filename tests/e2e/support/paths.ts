import { resolve } from "node:path";

/** The folder of the repository. */
const ROOT = resolve(import.meta.dirname, "../../..");

/** The app that `bun run build:e2e` builds. */
export const PROGRAM = resolve(ROOT, "target/debug/dapple.exe");

/** Where the tests write files, screenshots and logs. Git ignores it. */
export const OUTPUT = resolve(ROOT, "tests/out");

/** The invented settings from which every test file starts. */
export const SAMPLE = resolve(ROOT, "tests/fixtures/komorebi.json");

/** The folder where the app under test finds its settings. */
export const SETTINGS = resolve(OUTPUT, "settings");

/** The settings file of the app under test. */
export const SETTINGS_FILE = resolve(SETTINGS, "komorebi.json");

/** The invented script with hotkeys from which every test file starts. */
export const SAMPLE_SCRIPT = resolve(ROOT, "tests/fixtures/hotkeys.ahk");

/** The script of the app under test. */
export const SCRIPT = resolve(SETTINGS, "komorebi.ahk");

/** The invented file for whkd. Only the tests about it use it. */
export const SAMPLE_WHKDRC = resolve(ROOT, "tests/fixtures/whkdrc");

/** The file for whkd of the app under test. */
export const WHKDRC = resolve(SETTINGS, "whkdrc");

/** The commands that the stand-in for komorebic got. */
export const SENT_COMMANDS = resolve(OUTPUT, "sent-commands.txt");

/** Where the app under test keeps earlier versions of the settings file. */
export const BACKUPS = resolve(process.env["LOCALAPPDATA"] ?? "", "io.github.activeclientmods.dapple.e2e/backups");

/** Where the app under test keeps settings files under a name. */
export const PROFILES = resolve(process.env["LOCALAPPDATA"] ?? "", "io.github.activeclientmods.dapple.e2e/profiles");

/** Where the app under test keeps what was chosen for it. */
export const PREFERENCES = resolve(
  process.env["LOCALAPPDATA"] ?? "",
  "io.github.activeclientmods.dapple.e2e/preferences.json",
);

/** The log file of the build for these tests. */
export const LOG = resolve(process.env["LOCALAPPDATA"] ?? "", "io.github.activeclientmods.dapple.e2e/logs/dapple.log");

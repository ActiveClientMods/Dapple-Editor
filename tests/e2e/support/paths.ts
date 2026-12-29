import { resolve } from "node:path";

/** The folder of the repository. */
const ROOT = resolve(import.meta.dirname, "../../..");

/** The app that `bun run build:e2e` builds. */
export const PROGRAM = resolve(ROOT, "target/debug/dapple.exe");

/** Where the tests write files, screenshots and logs. Git ignores it. */
export const OUTPUT = resolve(ROOT, "tests/out");

/** The log file of the build for these tests. */
export const LOG = resolve(process.env["LOCALAPPDATA"] ?? "", "io.github.activeclientmods.dapple.e2e/logs/dapple.log");

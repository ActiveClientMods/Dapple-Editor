# Logging

Dapple writes one log file on your computer. It is never sent anywhere. "Open log" in the window opens it.

The file is `%LOCALAPPDATA%\io.github.activeclientmods.dapple\logs\dapple.log`. When it reaches 1 MB, a new one starts. The four newest older files stay next to it, as `dapple.1.log` to `dapple.4.log`.

## What is in it

- When the app started, and its version
- When a settings file was opened, its size, and the line of a mistake in it
- When a file with hotkeys was opened, and its size, but not its name
- When Dapple waited for keys to record, and whether it got some, but not which ones
- When a file was saved, its new size, or in a few words why it was not
- When a profile was added, used, updated, renamed or deleted, but not its name
- When changes were moved to a newer version of the file, and how many of them were lost
- Mistakes of the app, with the place in the code

## What is never in it

- Settings, neither their names nor their values
- Hotkeys, neither the keys nor what they do
- Titles of windows and names of programs

This is why some entries say little. Messages of libraries are left out, as they can quote the settings. Only `dapple` and `window` may write, see `WRITERS` in `src-tauri/src/log/mod.rs`. The message of an uncaught error is left out for the same reason. Its kind and its place in the code are kept.

## How to write to it

In Rust, use the macros of `tracing`. In the window, use LogTape with a category that starts with `window`:

```ts
getLogger(["window", "rules"]).info("Shows {count} rules", { count });
```

Only levels from `info` on are written.

| Level | When |
| --- | --- |
| `info` | Something that usually happens |
| `warn` | Something is wrong, but the app goes on |
| `error` | The app made a mistake |

An entry has the time in UTC, the level, the part of the app, a message and values.

## Errors that the user sees

A command in Rust that fails answers with a sentence that says what happened and what to do. The window shows it as it is. If a call fails in any other way, it is a mistake of the app: `describeFailure` in `src/backend` then writes it to the log and tells the user about the log.

A mistake that nothing in the window handles is logged too, and a notice above the lower edge says so. If a page can't be shown at all, the window offers to try it again. If the app can't even start, a message of Windows says what to do. See `logUncaughtErrors` in `src/log`, `App.svelte` and `src-tauri/src/start_failure.rs`.

# Development

## What you need

- Windows 11 with the Microsoft C++ build tools
- [Bun](https://bun.sh) 1.5
- [Node](https://nodejs.org) 26 for the end-to-end tests, as WebdriverIO doesn't run on Bun
- [Rust](https://rustup.rs). `rustup` installs the version in `rust-toolchain.toml` on the first build

komorebi is not needed. `bun install` installs the tools and sets up the commit hooks.

## Project layout

```
src/                  the window, in Svelte. It never touches files itself
  main.ts             starts the interface
  App.svelte          the whole window
  backend/            the one layer that talks to Rust, with types generated from the Rust types
  components/         parts of the interface that know nothing about settings
  features/           one folder for each thing the window can do
  layouts/            where komorebi puts the windows, see layouts.md
  log/                sends entries to the log file
  hotkeys/            reads commands and colours the files with hotkeys
  settings/           what settings mean: their kinds, words, pages and look, see look.md
  state/              what the window knows
  styles/             the design tokens, see DESIGN.md, and plain elements
src-tauri/            the app, in Rust
  src/desktop.rs      which monitors are connected, from komorebi or else from Windows
  src/files/          what the settings file and the one with hotkeys have in common: comparing, saving, earlier versions
  src/hotkeys/        the file with hotkeys that is open
  src/log/            writes the log file, see logging.md
  src/preferences/    what the user chose for Dapple itself
  src/question.rs     asks before something is lost
  src/settings/       the settings file that is open: editing, reviewing and saving it
  src/unsaved.rs      asks before changes are lost
  src/window.rs       opens the window and keeps WebView2 as quiet as it can be
  capabilities/       what the window may use
  tauri.conf.json     the window, its security policy and the build
  tauri.dev.conf.json the other name of the app during development
  tauri.e2e.conf.json what the build for the end-to-end tests may do besides
  tauri.installer.conf.json  adds the licences of all libraries to the installer
  installer/          the picture in the installer, and what it does besides
crates/document/      changes single values in a JSON file and keeps the rest of its text
crates/hotkey-programs/ finds the files of AutoHotkey and whkd, starts both again, and records keys
crates/hotkeys/       reads the hotkeys in a script or a whkdrc and changes single ones, without knowing files or programs
crates/komorebi/      everything that knows komorebi, behind one small interface
crates/programs/      runs other programs without a window and with a time limit
crates/saving/        replaces files safely and keeps backups
crates/schema/        describes settings from a JSON schema and checks values, see schema.md
crates/test-autohotkey/ stands in for AutoHotkey. It never runs a script
crates/test-komorebic/ stands in for komorebic, with invented answers
scripts/              starts the app for development, draws the logo, collects licences and prepares releases
tests/fixtures/       invented settings and hotkeys
tests/unit/           unit tests of the interface, in the same folders as the code they test
tests/e2e/            end-to-end tests of the real app
tests/installer/      installs the app, changes a setting and uninstalls it
```

## Commands

| Command | What it does |
| --- | --- |
| `bun run dev` | Starts the app with invented settings and hotkeys and reloads it after changes |
| `bun run build` | Builds the app and its installer into `target/release` |
| `bun run release 1.0.0` | Prepares a release, see [releases.md](releases.md) |
| `bun run icon` | Draws the logo, the icon and the picture in the installer again |
| `bun run lint` | Checks types, ESLint rules and formatting |
| `bun run lint:rust` | Checks the formatting of Rust code and runs Clippy |
| `bun run format` | Formats all code and fixes what ESLint can |
| `bun run test:unit` | Runs the unit tests of the interface |
| `bun run test:rust` | Runs the Rust tests and writes the types in `src/backend/generated` |
| `bun run test:e2e` | Builds the app with the test driver inside and runs the end-to-end tests |

TypeScript stays on version 6 until `typescript-eslint` supports version 7.

## komorebi and its license

komorebi is not open source, and its license restricts sharing software that is based on it. So Dapple only talks to it through its command line. Never add its code, its documentation or its JSON schema to this repository, and don't use its `komorebi-client` library.

## Never the real settings

`bun run dev` and the tests never touch the settings or the komorebi of your computer. They set `KOMOREBI_CONFIG_HOME` to a folder with invented settings, `target/dev` or `tests/out/settings`. The stand-in from `crates/test-komorebic` lies next to the app as `komorebic.exe`, where Windows looks first. It fails when the variable isn't set, instead of looking for a real file.

The same goes for scripts of AutoHotkey. A build for development only knows the stand-in `AutoHotkey64.exe` next to it, looks for scripts only in the folder with the invented settings, and believes that no script runs. For whkd there is no stand-in. Such a build believes that it doesn't run, and never starts it. See `autohotkey` and `whkd` in `src-tauri/src/main.rs`.

On many computers `KOMOREBI_CONFIG_HOME` already leads to real settings. So a build for development reads any file, but it only writes to the folder in `DAPPLE_INVENTED_SETTINGS` and to the one where Dapple keeps its own files. The same scripts set this variable, and give the app another name, so that an installed Dapple keeps its backups and preferences for itself. See `OnlyInside` in `src-tauri/src/settings`.

## Hotkeys

`crates/hotkeys` reads only as much of a script as it needs to find the hotkeys: lines, comments, brackets, texts and `#HotIf`. A `whkdrc` is simpler, so it reads all of it. It never writes a file anew. An edit replaces a piece of the text, reads the result again and compares it with what was expected. If any other hotkey would be different, the edit is refused. So a mistake in the reading leads to a refusal and not to a broken file.

The names and needs of the commands come from `komorebic --help` and `komorebic help <command>`, so they always fit to the installed version.

## Saving

The Rust part keeps the text of the file as it was read, and the changes. The window only sends edits and shows what comes back. A save goes through these steps and stops at the first problem:

1. Look for problems in the settings. One that was there before the changes doesn't count.
2. Compare the file on the disk with what was read.
3. Write a backup to `%LOCALAPPDATA%\io.github.activeclientmods.dapple\backups` and read it back.
4. Write the new content to a temporary file next to the old one.
5. Let `komorebic check` read the temporary file. If komorebi refuses it and accepted the old file, nothing is saved.
6. Compare the file on the disk once more and replace it. If another program has it open, wait and do both again, for about a second.

A script goes the same way. AutoHotkey reads its temporary file with `/validate`, which doesn't run it. Afterwards a script that runs is started again with `/restart`.

whkd has no such check. In measurements with version 0.2.10, it ended when it didn't know a key, and it silently ignored everything below any other line that it couldn't read. So `crates/hotkeys/src/whkd` finds these lines itself. They stay as they are until somebody corrects them, and no change can add one. After saving, a new whkd starts first, and the old one only ends when the new one still runs after 0.8 seconds.

whkd isn't open source, and its licence is like the one of komorebi. Nothing of it is in this repository, and CI doesn't install it.

The window also compares the file with the disk when it gets the focus. Without changes it just shows the new content. With changes the user chooses. Two windows would get in each other's way, so a second start only brings the first window to the front.

Restoring a backup goes the same way, but without asking komorebi. People must always get their old file back.

Using a profile goes the same way, with all checks, as a profile can come from somebody else. Profiles are plain copies of the settings file in `%LOCALAPPDATA%\io.github.activeclientmods.dapple\profiles`, see `src-tauri/src/profiles`. The name of the file is the name of the profile. What Windows doesn't allow there is written as `%` and two digits. A profile is in use when the file has the same bytes. `preferences.json` remembers the one that was used last, so that the list can tell when the file has changed since.

komorebi notices the new file by itself, but only after about 2 seconds. To make a change visible sooner, Dapple also sends the matching commands of `komorebic` right after the save, see `crates/komorebi/src/direct.rs`. It only does so when komorebi runs and uses this file, and only for what the save changed. A setting without a command, a workspace that nobody sees at the moment, or a monitor whose number isn't certain just waits for the file. With komorebi 0.1.41, a command took less than 0.2 seconds and a reload 2.4 seconds, and no window moved again when the reload followed. A build for development sends them only to the stand-in next to it.

The same commands show changes before they are saved, see `crates/komorebi/src/live.rs`. For each one, Dapple first finds the way back: the value in the file, or the one that `komorebic global-state` reports when the file has none. Without a way back, nothing is sent. `Live` remembers what komorebi shows, so a step is only sent when it changes something, and a workspace that is out of sight by now gets its old look back too. Dapple goes back when a change is undone, another file is opened, or the app closes. The stand-in writes these commands into the file that `DAPPLE_SENT_COMMANDS` names, and the end-to-end tests read it.

Some settings keep their old value until it is restarted, see [schema.md](schema.md).

## Comments

Every class, type, function, method and field has a comment that says what it does, also private ones. ESLint and Clippy check this.

## Commits and CI

A hook formats the staged files and stops the commit when types or lint rules fail. Another one rejects co-author lines.

`.github/workflows/ci.yml` runs all checks for every pull request and every push to `main`. The rules for `main` only allow changes through a pull request whose `ci` job passed. This also applies to admins.

## End-to-end tests

The tests start the real app. A small WebDriver server is built into it for this, behind the Cargo feature `e2e`. When a test fails, a screenshot and the logs are in `tests/out`. CI attaches them to the run.

## The installer

Tauri makes it with NSIS. It installs for one user, needs no administrator, and isn't signed. `licenses.txt` in it has the licences of all libraries.

CI installs each build, changes a setting with it, compares the file and uninstalls it, see `tests/installer/check-installer.ps1`. The published app has no test driver, so the script reads the window like a screen reader does. It refuses to run where Dapple is already installed.

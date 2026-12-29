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
  settings/           what settings mean: their kinds, words, pages and changes
  state/              what the window knows
  styles/             the design tokens, see DESIGN.md, and plain elements
src-tauri/            the app, in Rust
  src/log/            writes the log file, see logging.md
  src/settings/       the settings file that is open
  src/window.rs       opens the window and keeps WebView2 as quiet as it can be
  capabilities/       what the window may use
  tauri.conf.json     the window, its security policy and the build
  tauri.e2e.conf.json what the build for the end-to-end tests may do besides
crates/document/      changes single values in a JSON file and keeps the rest of its text
crates/komorebi/      everything that knows komorebi, behind one small interface
crates/saving/        replaces files safely and keeps backups
crates/schema/        describes settings from a JSON schema and checks values, see schema.md
crates/test-komorebic/ stands in for komorebic, with invented answers
scripts/              starts the app for development
tests/fixtures/       invented settings
tests/unit/           unit tests of the interface, in the same folders as the code they test
tests/e2e/            end-to-end tests of the real app
```

## Commands

| Command | What it does |
| --- | --- |
| `bun run dev` | Starts the app with invented settings and reloads it after changes |
| `bun run build` | Builds the app into `target/release` |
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

## Comments

Every class, type, function, method and field has a comment that says what it does, also private ones. ESLint and Clippy check this.

## Commits and CI

A hook formats the staged files and stops the commit when types or lint rules fail. Another one rejects co-author lines.

`.github/workflows/ci.yml` runs all checks for every pull request and every push to `main`. The rules for `main` only allow changes through a pull request whose `ci` job passed. This also applies to admins.

## End-to-end tests

The tests start the real app. A small WebDriver server is built into it for this, behind the Cargo feature `e2e`. When a test fails, a screenshot and the logs are in `tests/out`. CI attaches them to the run.

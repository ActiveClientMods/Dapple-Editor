import { describe, expect, mock, test } from "bun:test";
import type { SettingsFile } from "../../../src/backend/generated/SettingsFile";
import { OpenFile } from "../../../src/state/open-file.svelte";

const file: SettingsFile = { path: "C:\\a\\komorebi.json", text: "{}", mistake: null };
const other: SettingsFile = { path: "C:\\b\\other.json", text: "[]", mistake: null };

/**
 * A backend that opens the two files.
 *
 * @param replaced - What it should do instead.
 * @returns The backend.
 */
function backend(replaced: Partial<ConstructorParameters<typeof OpenFile>[0]> = {}) {
  return {
    findSettings: () => Promise.resolve(file),
    chooseSettings: () => Promise.resolve(other),
    readSettingsAgain: () => Promise.resolve(file),
    openInEditor: () => Promise.resolve(),
    ...replaced,
  };
}

/**
 * Fails as the Rust part does, with a sentence.
 *
 * @returns A promise that rejects.
 */
function fail(): Promise<never> {
  // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Tauri rejects with the text from Rust
  return Promise.reject("It can't be read.");
}

describe("Given a file that komorebi uses", () => {
  describe("When it is looked for", () => {
    test("Then it is open", async () => {
      const openFile = new OpenFile(backend());
      await openFile.find();
      expect(openFile.file).toEqual(file);
      expect(openFile.isBusy).toBeFalse();
    });
  });

  describe("When another one is chosen", () => {
    test("Then that one is open", async () => {
      const openFile = new OpenFile(backend());
      await openFile.find();
      await openFile.choose();
      expect(openFile.file).toEqual(other);
    });
  });

  describe("When the dialog is closed without choosing", () => {
    test("Then the first one stays open", async () => {
      const openFile = new OpenFile(backend({ chooseSettings: () => Promise.resolve(null) }));
      await openFile.find();
      await openFile.choose();
      expect(openFile.file).toEqual(file);
    });
  });

  describe("When another one can't be read", () => {
    test("Then the first one stays open, and the reason is known until something works", async () => {
      const openFile = new OpenFile(backend({ chooseSettings: fail }));
      await openFile.find();
      await openFile.choose();
      expect(openFile.file).toEqual(file);
      expect(openFile.failure).toBe("It can't be read.");

      await openFile.readAgain();
      expect(openFile.failure).toBeUndefined();
    });
  });

  describe("When a dialog is open and something else is asked for", () => {
    test("Then only the dialog counts", async () => {
      const dialog = Promise.withResolvers<SettingsFile>();
      const readSettingsAgain = mock(() => Promise.resolve(file));
      const openFile = new OpenFile(backend({ chooseSettings: () => dialog.promise, readSettingsAgain }));

      const choosing = openFile.choose();
      await openFile.readAgain();
      expect(openFile.isBusy).toBeTrue();
      dialog.resolve(other);
      await choosing;

      expect(readSettingsAgain).not.toHaveBeenCalled();
      expect(openFile.file).toEqual(other);
    });
  });
});

describe("Given no file", () => {
  describe("When it is looked for", () => {
    test("Then none is open, and nothing went wrong", async () => {
      const openFile = new OpenFile(backend({ findSettings: () => Promise.resolve(null) }));
      await openFile.find();
      expect(openFile.file).toBeUndefined();
      expect(openFile.failure).toBeUndefined();
    });
  });
});

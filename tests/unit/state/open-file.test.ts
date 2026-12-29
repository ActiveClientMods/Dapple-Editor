import { describe, expect, mock, test } from "bun:test";
import type { SettingsEdit } from "../../../src/backend/generated/SettingsEdit";
import type { SettingsFile } from "../../../src/backend/generated/SettingsFile";
import { OpenFile } from "../../../src/state/open-file.svelte";
import { FakeBackend } from "../support/fake-backend";

const file = new FakeBackend().view();
const other: SettingsFile = { ...file, path: "C:\\b\\other.json" };

/**
 * A backend that opens the two files.
 *
 * @param replaced - What it should do instead.
 * @returns The backend.
 */
function backend(replaced: Partial<FakeBackend> = {}): FakeBackend {
  return Object.assign(new FakeBackend(), { chooseSettings: () => Promise.resolve(other) }, replaced);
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
      expect(openFile.steps.isBusy).toBeFalse();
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
      expect(openFile.steps.failure).toBe("It can't be read.");

      await openFile.readAgain();
      expect(openFile.steps.failure).toBeUndefined();
    });
  });

  describe("When a dialog is open and something else is asked for", () => {
    test("Then it waits until the dialog is closed", async () => {
      const dialog = Promise.withResolvers<SettingsFile>();
      const readSettingsAgain = mock(() => Promise.resolve(file));
      const openFile = new OpenFile(backend({ chooseSettings: () => dialog.promise, readSettingsAgain }));

      const choosing = openFile.choose();
      const reading = openFile.readAgain();
      await Bun.sleep(0);
      expect(openFile.steps.isBusy).toBeTrue();
      expect(readSettingsAgain).not.toHaveBeenCalled();

      dialog.resolve(other);
      await choosing;
      expect(openFile.file).toEqual(other);
      await reading;
      expect(openFile.file).toEqual(file);
      expect(openFile.steps.isBusy).toBeFalse();
    });
  });
});

describe("Given a file with a change", () => {
  /** The change. */
  const edit: SettingsEdit = { kind: "set", path: ["border_width"], value: 4 };

  describe("When it is undone and brought back", () => {
    test("Then the settings follow, and it is known what is possible", async () => {
      const settings = new FakeBackend();
      const openFile = new OpenFile(settings);
      await openFile.find();
      expect([openFile.canUndo, openFile.canRedo]).toEqual([false, false]);
      await openFile.edit(() => edit);
      expect([openFile.canUndo, openFile.canRedo]).toEqual([true, false]);
      await openFile.undo();
      expect(settings.current).toEqual({});
      expect([openFile.canUndo, openFile.canRedo]).toEqual([false, true]);
      await openFile.redo();
      expect(settings.current).toEqual({ border_width: 4 });
    });
  });

  describe("When it is undone before it is done", () => {
    test("Then undoing waits for it", async () => {
      const settings = new FakeBackend();
      const openFile = new OpenFile(settings);
      await openFile.find();
      void openFile.edit(() => edit);
      await openFile.undo();
      expect(settings.current).toEqual({});
      expect(openFile.canRedo).toBeTrue();
    });
  });

  describe("When it can't be made", () => {
    test("Then the settings stay, and the reason is known", async () => {
      const openFile = new OpenFile(backend({ editSettings: fail }));
      await openFile.find();
      await openFile.edit(() => edit);
      expect(openFile.file).toEqual(file);
      expect(openFile.steps.failure).toBe("It can't be read.");
    });
  });
});

describe("Given no file", () => {
  describe("When it is looked for", () => {
    test("Then none is open, and nothing went wrong", async () => {
      const openFile = new OpenFile(backend({ findSettings: () => Promise.resolve(null) }));
      await openFile.find();
      expect(openFile.file).toBeUndefined();
      expect(openFile.steps.failure).toBeUndefined();
    });
  });
});

import { describe, expect, mock, test } from "bun:test";
import { OpenFile } from "../../../src/state/open-file.svelte";
import { Saving } from "../../../src/state/saving.svelte";
import { fail } from "../support/fail";
import { FakeBackend } from "../support/fake-backend";

/** An open file and what saves it. */
interface Opened {
  /** Stands in for the Rust part. */
  backend: FakeBackend;
  /** The file. */
  openFile: OpenFile;
  /** Saves it. */
  saving: Saving;
}

/**
 * Opens a file with two settings.
 *
 * @param replaced - What the Rust part does instead.
 * @returns The file without changes.
 */
async function open(replaced: Partial<FakeBackend> = {}): Promise<Opened> {
  const backend = Object.assign(new FakeBackend({ width: 4, offset: 0 }), replaced);
  const openFile = new OpenFile(backend);
  await openFile.find();
  return { backend, openFile, saving: new Saving(backend, openFile) };
}

/**
 * Opens a file and changes the width to 7.
 *
 * @param replaced - What the Rust part does instead.
 * @returns The file with one change.
 */
async function openAndChange(replaced: Partial<FakeBackend> = {}): Promise<Opened> {
  const opened = await open(replaced);
  await setWidth(opened.openFile, 7);
  return opened;
}

/**
 * Changes the width.
 *
 * @param openFile - The file.
 * @param value - The new width.
 * @returns A promise that is done when it is changed.
 */
function setWidth(openFile: OpenFile, value: number): Promise<void> {
  return openFile.edit(() => ({ kind: "set", path: ["width"], value }));
}

describe("Given a change", () => {
  describe("When it is saved", () => {
    test("Then the disk has it, nothing waits, and the message goes with the next change", async () => {
      const { backend, openFile, saving } = await openAndChange();
      expect(await saving.save()).toBe("saved");
      expect(backend.disk).toEqual({ width: 7, offset: 0 });
      expect(openFile.changes).toEqual([]);
      expect(saving.messages).toEqual(["Saved."]);
      expect(saving.isSaving).toBeFalse();

      await setWidth(openFile, 8);
      expect(saving.messages).toEqual([]);
    });
  });

  describe("When it is saved before it is made", () => {
    test("Then saving waits for it", async () => {
      const { backend, openFile, saving } = await open();
      void setWidth(openFile, 9);
      await saving.save();
      expect(backend.disk).toEqual({ width: 9, offset: 0 });
    });
  });

  describe("When it has a problem", () => {
    test("Then nothing is saved, and the answer says so", async () => {
      const { backend, openFile, saving } = await openAndChange({
        problems: [{ path: ["width"], place: "width", message: "It is too much.", isNew: true }],
      });
      expect(await saving.save()).toBe("hasProblems");
      expect(backend.disk).toEqual({ width: 4, offset: 0 });
      expect(openFile.changes).toHaveLength(1);
    });
  });

  describe("When it can't be saved", () => {
    test("Then the reason is known and the change stays", async () => {
      const { openFile, saving } = await openAndChange({ saveSettings: () => fail("The disk is full.") });
      expect(await saving.save()).toBeUndefined();
      expect(openFile.steps.failure).toBe("The disk is full.");
      expect(openFile.changes).toHaveLength(1);
      expect(saving.isSaving).toBeFalse();
    });
  });
});

describe("Given a saved change", () => {
  describe("When the save is taken back", () => {
    test("Then the old version is on the disk, and the new one can be brought back", async () => {
      const { backend, saving } = await openAndChange();
      expect(saving.canTakeBack).toBeFalse();
      await saving.save();
      await saving.takeBack();
      expect(backend.disk).toEqual({ width: 4, offset: 0 });
      expect(saving.messages).toEqual(["Restored."]);
      await saving.takeBack();
      expect(backend.disk).toEqual({ width: 7, offset: 0 });
    });
  });

  describe("When an old version is asked for and another program changed the file", () => {
    test("Then nothing is overwritten, and the new content is shown", async () => {
      const { backend, saving } = await openAndChange();
      await saving.save();
      backend.disk = { width: 1 };
      await saving.restore(0);
      expect(backend.disk).toEqual({ width: 1 });
      expect(backend.current).toEqual({ width: 1 });
      expect(saving.conflict).toBeUndefined();
    });
  });

  describe("When the user wants to keep newer changes instead of restoring", () => {
    test("Then nothing happens", async () => {
      const { openFile, saving } = await openAndChange({ restoreBackup: () => Promise.resolve(null) });
      await saving.restore(0);
      expect(openFile.changes).toHaveLength(1);
      expect(saving.messages).toEqual([]);
    });
  });
});

describe("Given no change", () => {
  describe("When it is saved", () => {
    test("Then nothing is written", async () => {
      const saveSettings = mock(() => fail("Never."));
      const { saving } = await open({ saveSettings });
      expect(await saving.save()).toBeUndefined();
      expect(saveSettings).not.toHaveBeenCalled();
    });
  });

  describe("When another program changed the file and the user comes back", () => {
    test("Then the new content is there, and the user hears about it", async () => {
      const { backend, openFile, saving } = await open();
      backend.disk = { width: 5 };
      await saving.look();
      expect(openFile.file).toEqual(backend.view());
      expect(backend.current).toEqual({ width: 5 });
      expect(saving.conflict).toBeUndefined();
      expect(saving.messages).toEqual(["Another program changed the file. Dapple shows its new content."]);
    });
  });
});

describe("Given a change in a file that another program changed too", () => {
  /** What the other program wrote. */
  const newer = { width: 4, offset: 3 };

  /**
   * Changes the width here and the offset on the disk.
   *
   * @returns The file after the user came back.
   */
  async function meet(): Promise<Opened> {
    const opened = await openAndChange();
    opened.backend.disk = newer;
    await opened.saving.look();
    return opened;
  }

  describe("When the user comes back", () => {
    test("Then they are asked, and nothing happened to their change", async () => {
      const { backend, openFile, saving } = await meet();
      expect(saving.conflict).toBe("changed");
      expect(openFile.changes).toHaveLength(1);
      expect(backend.disk).toEqual(newer);
    });
  });

  describe("When they apply their change again", () => {
    test("Then both are there, and only their own waits to be saved", async () => {
      const { backend, openFile, saving } = await meet();
      await saving.reapply();
      expect(backend.current).toEqual({ width: 7, offset: 3 });
      expect(openFile.changes).toEqual([{ path: ["width"], before: 4, after: 7 }]);
      expect(saving.conflict).toBeUndefined();
      expect(saving.lost).toEqual([]);
      await saving.save();
      expect(backend.disk).toEqual({ width: 7, offset: 3 });
    });
  });

  describe("When they apply their change again and the same setting differs", () => {
    test("Then it is lost, and known until the user has read it", async () => {
      const { backend, saving } = await openAndChange();
      backend.disk = { width: 5, offset: 0 };
      await saving.reapply();
      expect(backend.current).toEqual({ width: 5, offset: 0 });
      expect(saving.lost).toEqual([{ path: ["width"], before: 4, after: 7 }]);
      expect(saving.messages).toEqual([]);
      saving.forgetLost();
      expect(saving.lost).toEqual([]);
    });
  });

  describe("When they drop their change", () => {
    test("Then only the new content is there", async () => {
      const { backend, openFile, saving } = await meet();
      await saving.drop();
      expect(backend.current).toEqual(newer);
      expect(openFile.changes).toEqual([]);
      expect(saving.conflict).toBeUndefined();
    });
  });

  describe("When they keep editing", () => {
    test("Then they are only asked again when they save, and nothing is overwritten", async () => {
      const { backend, saving } = await meet();
      saving.keepEditing();
      expect(saving.conflict).toBeUndefined();
      await saving.look();
      expect(saving.conflict).toBeUndefined();

      expect(await saving.save()).toBe("changedOnDisk");
      expect(saving.conflict).toBe("changed");
      expect(backend.disk).toEqual(newer);
    });
  });

  describe("When the other program takes its change back", () => {
    test("Then there is nothing to decide any more", async () => {
      const { backend, saving } = await meet();
      backend.disk = { width: 4, offset: 0 };
      await saving.look();
      expect(saving.conflict).toBeUndefined();
    });
  });

  describe("When another file is opened instead", () => {
    test("Then the question is gone", async () => {
      const { openFile, saving } = await meet();
      await openFile.choose();
      expect(saving.conflict).toBeUndefined();
    });
  });
});

describe("Given a file that is gone", () => {
  describe("When the user comes back", () => {
    test("Then they hear about it, and the settings stay in the window", async () => {
      const { backend, openFile, saving } = await open();
      backend.disk = undefined;
      await saving.look();
      expect(saving.conflict).toBe("missing");
      expect(openFile.file).toBeDefined();
    });
  });
});

describe("Given a failure that the user hasn't read yet", () => {
  describe("When they come back to the window", () => {
    test("Then it is still there", async () => {
      const { openFile, saving } = await openAndChange({ saveSettings: () => fail("The disk is full.") });
      await saving.save();
      await saving.look();
      expect(openFile.steps.failure).toBe("The disk is full.");
    });
  });
});

describe("Given a file that can't be compared", () => {
  describe("When the user comes back", () => {
    test("Then the reason is known until it works", async () => {
      const compareWithDisk = mock(() => Promise.resolve("same" as const));
      compareWithDisk.mockImplementationOnce(() => fail("Windows denies it."));
      const { saving } = await open({ compareWithDisk });
      await saving.look();
      expect(saving.failure).toBe("Windows denies it.");
      await saving.look();
      expect(saving.failure).toBeUndefined();
    });
  });
});

describe("Given no file", () => {
  describe("When the user comes back", () => {
    test("Then nothing is compared", async () => {
      const compareWithDisk = mock(() => fail("Never."));
      const { saving } = await open({ findSettings: () => Promise.resolve(null), compareWithDisk });
      await saving.look();
      expect(compareWithDisk).not.toHaveBeenCalled();
    });
  });
});

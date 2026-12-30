import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import { FakeBackend } from "../../support/fake-backend";
import type { FakeHotkeyBackend } from "../../support/fake-hotkey-backend";
import { startApp } from "../../support/start-app";

/**
 * Starts the app and goes to the hotkeys.
 *
 * @param prepare - Changes the script before it is found.
 * @returns The stand-in with the script.
 */
async function open(prepare: (hotkeys: FakeHotkeyBackend) => void = () => undefined): Promise<FakeHotkeyBackend> {
  const backend = new FakeBackend();
  prepare(backend.hotkeys);
  await startApp(backend);
  await fireEvent.click(await screen.findByRole("button", { name: "Hotkeys" }));
  await screen.findByRole("heading", { name: "Hotkeys", level: 1 });
  return backend.hotkeys;
}

/**
 * Opens a hotkey.
 *
 * @param keys - The start of its text.
 */
async function unfold(keys: RegExp): Promise<void> {
  await fireEvent.click(await screen.findByRole("button", { name: keys }));
}

/**
 * Writes into a field and leaves it.
 *
 * @param name - The name of the field.
 * @param value - The text.
 */
async function write(name: string, value: string): Promise<void> {
  const field = await screen.findByRole("textbox", { name });
  await fireEvent.input(field, { target: { value } });
  await fireEvent.change(field, { target: { value } });
}

/**
 * Searches a command and chooses the first one that fits.
 *
 * @param text - What to search.
 */
async function pick(text: string): Promise<void> {
  const field = await screen.findByRole("combobox", { name: "Command" });
  await fireEvent.click(field);
  await fireEvent.input(field, { target: { value: text } });
  await fireEvent.keyDown(field, { key: "Enter" });
}

describe("Given a script with hotkeys", () => {
  describe("When its page is opened", () => {
    test("Then the hotkeys are in their groups, and nothing is changed", async () => {
      await open();
      expect(await screen.findByRole("heading", { name: "Focus" })).toBeTruthy();
      expect(screen.getByRole("button", { name: /H\s*focus left/ })).toBeTruthy();
      expect(screen.getByText("isResizing")).toBeTruthy();
      expect(screen.getByText("C:\\a\\komorebi.ahk")).toBeTruthy();
      expect(screen.getByRole("button", { name: "Save" }).getAttribute("aria-disabled")).toBe("true");
    });
  });

  describe("When other keys are written", () => {
    test("Then the change waits, can be undone, and is saved", async () => {
      const backend = await open();
      await unfold(/focus left/);
      await write("Keys", "Alt + J");
      await fireEvent.click(await screen.findByRole("button", { name: "Review 1 change" }));
      expect(await screen.findByRole("heading", { name: "Review hotkeys" })).toBeTruthy();
      expect(await screen.findByText(/Alt \+ J/)).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Undo (Ctrl+Z)" }));
      expect(await screen.findByText("No change waits to be saved.")).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Redo (Ctrl+Y)" }));
      await screen.findByRole("button", { name: "Review 1 change" });
      await fireEvent.click(screen.getByRole("button", { name: "Save" }));
      expect(await screen.findByText(/AutoHotkey uses the new hotkeys/)).toBeTruthy();
      expect(backend.disk?.[0]?.keys).toBe("Alt + J");
    });
  });

  describe("When the keys belong to another hotkey", () => {
    test("Then the field says so and keeps the text, and nothing is changed", async () => {
      const backend = await open();
      await unfold(/focus left/);
      await write("Keys", "Alt + O");
      expect(await screen.findByText(/already belongs to another hotkey/)).toBeTruthy();
      expect(screen.getByRole<HTMLInputElement>("textbox", { name: "Keys" }).value).toBe("Alt + O");
      expect(backend.current[0]?.keys).toBe("Alt + H");
    });
  });

  describe("When keys are recorded", () => {
    test("Then the hotkey has them", async () => {
      const backend = await open();
      await unfold(/focus left/);
      await fireEvent.click(await screen.findByRole("button", { name: "Record" }));
      await waitFor(() => {
        expect(backend.current[0]?.keys).toBe("Win + K");
      });
    });

    test("Then nothing is changed if the user cancels", async () => {
      const backend = await open((hotkeys) => {
        hotkeys.pressed = undefined;
      });
      await unfold(/focus left/);
      await fireEvent.click(await screen.findByRole("button", { name: "Record" }));
      expect(await screen.findByText("Press the keys now")).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
      expect(await screen.findByRole("button", { name: "Record" })).toBeTruthy();
      expect(backend.current).toBe(backend.disk ?? []);
    });
  });

  describe("When another command is chosen", () => {
    test("Then its value can be chosen too", async () => {
      const backend = await open();
      await unfold(/focus left/);
      const direction = await screen.findByRole("combobox", { name: "Operation direction" });
      await fireEvent.change(direction, { target: { value: "2" } });
      await waitFor(() => {
        expect(backend.current[0]?.action).toEqual({ kind: "command", command: "focus up" });
      });
    });

    test("Then the script only gets it when nothing is missing", async () => {
      const backend = await open();
      await unfold(/focus left/);
      await pick("workspace");
      expect(await screen.findByText(/“Target” is missing/)).toBeTruthy();
      expect(backend.current).toBe(backend.disk ?? []);
      await write("Target", "3");
      await waitFor(() => {
        expect(backend.current[0]?.action).toEqual({ kind: "command", command: "focus-workspace 3" });
      });
      expect(screen.queryByText(/is missing/)).toBeNull();
    });
  });

  describe("When a command becomes own code", () => {
    test("Then nothing is changed until there is some", async () => {
      const backend = await open();
      await unfold(/focus left/);
      await fireEvent.click(await screen.findByRole("radio", { name: "Own code" }));
      expect(backend.current).toBe(backend.disk ?? []);
      await write("Code", "Beep()");
      await waitFor(() => {
        expect(backend.current[0]?.action).toEqual({ kind: "code", code: "Beep()" });
      });
    });
  });

  describe("When a hotkey is removed", () => {
    test("Then only the others are left", async () => {
      const backend = await open();
      await fireEvent.click(await screen.findByRole("button", { name: "Remove Alt + O" }));
      await waitFor(() => {
        expect(screen.queryByRole("button", { name: "Remove Alt + O" })).toBeNull();
      });
      expect(backend.current.map(({ keys }) => keys)).toEqual(["Alt + H", "Esc"]);
    });
  });

  describe("When a hotkey is added", () => {
    test("Then it needs keys and something to do, and gets its place in the group", async () => {
      const backend = await open();
      await fireEvent.click(await screen.findByRole("button", { name: "Add hotkey to Focus" }));
      const form = within(screen.getByRole("group", { name: "New hotkey in Focus" }));
      const add = form.getByRole("button", { name: "Add" });
      await write("Keys", "Alt + F");
      expect(add.getAttribute("aria-disabled")).toBe("true");
      await pick("float");
      await waitFor(() => {
        expect(add.getAttribute("aria-disabled")).toBe("false");
      });
      await fireEvent.click(add);
      await waitFor(() => {
        expect(screen.queryByRole("group", { name: "New hotkey in Focus" })).toBeNull();
      });
      expect(backend.current[2]).toMatchObject({
        keys: "Alt + F",
        action: { kind: "command", command: "toggle-float" },
        title: "Focus",
      });
    });

    test("Then keys that are taken are refused, and nothing written is lost", async () => {
      await open();
      await fireEvent.click(await screen.findByRole("button", { name: "Add hotkey to Focus" }));
      await write("Keys", "Alt + H");
      await pick("float");
      const add = screen.getByRole("button", { name: "Add" });
      await waitFor(() => {
        expect(add.getAttribute("aria-disabled")).toBe("false");
      });
      await fireEvent.click(add);
      expect(await screen.findByText(/already belongs to another hotkey/)).toBeTruthy();
      expect(screen.getByRole<HTMLInputElement>("textbox", { name: "Keys" }).value).toBe("Alt + H");
    });
  });

  describe("When a letter alone becomes a hotkey", () => {
    test("Then a warning says that it can't be written any more", async () => {
      await open();
      await unfold(/focus left/);
      await write("Keys", "H");
      expect(await screen.findByText(/can't write its character any more/)).toBeTruthy();
    });
  });

  describe("When it calls a function", () => {
    test("Then only the keys can be changed", async () => {
      await open();
      await unfold(/Calls the function/);
      expect(await screen.findByText(/Change that in a text editor/)).toBeTruthy();
      expect(screen.queryByRole("radio")).toBeNull();
    });
  });

  describe("When the saved script is restored", () => {
    test("Then the old hotkeys are back", async () => {
      const backend = await open();
      await fireEvent.click(await screen.findByRole("button", { name: "Remove Alt + O" }));
      await screen.findByRole("button", { name: "Review 1 change" });
      await fireEvent.click(screen.getByRole("button", { name: "Save" }));
      await fireEvent.click(await screen.findByRole("button", { name: /^Restore/ }));
      expect(await screen.findByText("Restored.")).toBeTruthy();
      expect(backend.disk).toHaveLength(3);
    });
  });
});

describe("Given a script that another program changed too", () => {
  describe("When the user comes back and loads it", () => {
    test("Then the lost hotkey is named", async () => {
      const backend = await open();
      await unfold(/focus left/);
      await write("Keys", "Alt + J");
      await screen.findByRole("button", { name: "Review 1 change" });
      backend.disk = [];
      await fireEvent.focus(window);
      expect(await screen.findByText(/Another program changed the script/)).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Load it and apply my changes again" }));
      expect(await screen.findByText("Alt + J")).toBeTruthy();
    });
  });
});

describe("Given no script that can be edited", () => {
  describe("When none is found", () => {
    test("Then the user can choose one", async () => {
      const backend = await open((hotkeys) => {
        hotkeys.disk = undefined;
      });
      const choose = await screen.findByRole("button", { name: "Choose a file" });
      backend.disk = [{ keys: "Alt + X", action: { kind: "code", code: "Reload" } }];
      await fireEvent.click(choose);
      expect(await screen.findByRole("button", { name: /Reload/ })).toBeTruthy();
    });
  });

  describe("When it has a mistake", () => {
    test("Then the reason and its line are shown", async () => {
      await open((hotkeys) => {
        hotkeys.mistake = { kind: "broken", message: "This is a script of AutoHotkey 1.", line: 2 };
      });
      expect(await screen.findByText("This is a script of AutoHotkey 1.")).toBeTruthy();
      expect(document.querySelector("mark")?.closest("[data-line]")?.getAttribute("data-line")).toBe("2");
      expect(screen.queryByRole("button", { name: "Save" })).toBeNull();
    });
  });
});

describe("Given a file for whkd", () => {
  /**
   * Makes the file one for whkd.
   *
   * @param backend - The stand-in with the file.
   */
  function useWhkd(backend: FakeHotkeyBackend): void {
    backend.program = "whkd";
    backend.disk = [
      { keys: "Alt + H", action: { kind: "command", command: "focus left" } },
      { keys: "Alt + N", action: { kind: "perProgram", lines: "Default : dir\nfirefox : Ignore" } },
    ];
  }

  describe("When its page is opened", () => {
    test("Then it says whose keys these are, and shows what differs in each program", async () => {
      await open(useWhkd);
      expect(await screen.findByText(/your file for whkd/)).toBeTruthy();
      expect(screen.getByText("C:\\a\\whkdrc")).toBeTruthy();
      await unfold(/Different in each program/);
      expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Programs" }).value).toBe(
        "Default : dir\nfirefox : Ignore",
      );
    });
  });

  describe("When a command becomes different in each program", () => {
    test("Then nothing is changed until there are some", async () => {
      const backend = await open(useWhkd);
      await unfold(/focus left/);
      await fireEvent.click(await screen.findByRole("radio", { name: "By program" }));
      expect(backend.current).toBe(backend.disk ?? []);
      await write("Programs", "Default : dir");
      await waitFor(() => {
        expect(backend.current[0]?.action).toEqual({ kind: "perProgram", lines: "Default : dir" });
      });
    });
  });
});

describe("Given a file with lines that whkd can't read", () => {
  /**
   * Adds two of them.
   *
   * @param backend - The stand-in with the file.
   */
  function useBroken(backend: FakeHotkeyBackend): void {
    backend.program = "whkd";
    backend.broken = [
      { name: { first: 2, text: "enter : dir" }, line: 3, message: "It is called return.", suggestion: "return : dir" },
      { name: { first: 4, text: "h / j : dir" }, line: 5, message: "There is no slash.", suggestion: null },
    ];
  }

  describe("When the page is opened", () => {
    test("Then the reasons are there, and all other hotkeys too", async () => {
      await open(useBroken);
      expect(await screen.findByText("Lines that whkd can't read")).toBeTruthy();
      expect(screen.getByText("There is no slash.", { exact: false })).toBeTruthy();
      expect(screen.getByRole("button", { name: "Remove Alt + H" })).toBeTruthy();
      expect(screen.getAllByRole("button", { name: "Correct it" })).toHaveLength(1);
    });
  });

  describe("When one is corrected with a click and the other one is removed", () => {
    test("Then the section is gone", async () => {
      const backend = await open(useBroken);
      await fireEvent.click(await screen.findByRole("button", { name: "Correct it" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Remove line 5" }));
      await waitFor(() => {
        expect(screen.queryByText("Lines that whkd can't read")).toBeNull();
      });
      expect(backend.current.at(-1)?.keys).toBe("return : dir");
    });
  });

  describe("When the new text is wrong too", () => {
    test("Then the field says why and keeps it", async () => {
      await open(useBroken);
      await write("Line 5 of the file", "h, j : dir");
      expect(await screen.findByText("whkd still can't read this.")).toBeTruthy();
      expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Line 5 of the file" }).value).toBe("h, j : dir");
    });
  });
});

describe("Given a script of AutoHotkey", () => {
  describe("When a hotkey is opened", () => {
    test("Then nothing can be different in each program, as only whkd has that", async () => {
      await open();
      await unfold(/focus left/);
      expect(await screen.findByRole("radio", { name: "Own code" })).toBeTruthy();
      expect(screen.queryByRole("radio", { name: "By program" })).toBeNull();
    });
  });
});

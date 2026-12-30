import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { describeSetting, EDGES, LAYOUT, THEME, WHOLE } from "../../support/settings";
import { showPage } from "../../support/show-page";

/**
 * Writes something into a field and leaves it.
 *
 * @param field - The field.
 * @param value - The text.
 * @returns A promise that is done when the field knows it.
 */
async function write(field: HTMLElement, value: string): Promise<void> {
  await fireEvent.change(field, { target: { value } });
}

describe("Given a number with a default", () => {
  const width = describeSetting("border_width", WHOLE, { default: 8 });

  describe("When the file doesn't have it", () => {
    test("Then the default is shown, and nothing can be reset", async () => {
      await showPage([width]);
      expect(screen.getByRole<HTMLInputElement>("spinbutton", { name: "Border width" }).value).toBe("8");
      expect(screen.queryByRole("button", { name: /Use default/ })).toBeNull();
    });
  });

  describe("When another number is written", () => {
    test("Then it is changed and marked, and the default takes it out of the file again", async () => {
      const { backend } = await showPage([width], { border_width: 4 });
      await write(screen.getByRole("spinbutton"), "12");
      await waitFor(() => {
        expect(backend.current).toEqual({ border_width: 12 });
      });
      expect(await screen.findByText("Changed:")).toBeTruthy();

      await fireEvent.click(screen.getByRole("button", { name: "Use default: Border width" }));

      await waitFor(() => {
        expect(backend.current).toEqual({});
      });
      expect(screen.getByRole<HTMLInputElement>("spinbutton").value).toBe("8");
    });
  });

  describe("When something is written that komorebi would refuse", () => {
    test("Then the field says why, and the file stays as it is", async () => {
      const { backend } = await showPage([width], { border_width: 4 });
      const field = screen.getByRole("spinbutton");
      for (const [text, reason] of [
        ["4.5", "Write a whole number."],
        ["", "Write a number."],
        ["1001", "Write 1000 or less."],
        ["-1001", "Write -1000 or more."],
      ] as const) {
        await write(field, text);
        expect(screen.getByRole("alert").textContent).toBe(reason);
      }
      expect(field.getAttribute("aria-invalid")).toBe("true");
      expect(backend.current).toEqual({ border_width: 4 });
    });
  });
});

describe("Given a setting whose default is written in the file", () => {
  describe("When a switch is turned off and on again", () => {
    test("Then only the value that isn't the default can be reset", async () => {
      const border = describeSetting("border", { kind: "switch" }, { default: true });
      const { backend } = await showPage([border], { border: true });
      expect(screen.queryByRole("button", { name: /Use default/ })).toBeNull();

      await fireEvent.click(screen.getByRole("switch"));
      expect(await screen.findByRole("button", { name: "Use default: Border" })).toBeTruthy();

      await fireEvent.click(screen.getByRole("switch"));
      await waitFor(() => {
        expect(screen.queryByRole("button", { name: /Use default/ })).toBeNull();
      });
      expect(backend.current).toEqual({ border: true });
    });
  });

  describe("When a number goes past the saved one and the default", () => {
    test("Then the default is named all the time", async () => {
      const { backend } = await showPage([describeSetting("border_width", WHOLE, { default: 8 })], { border_width: 6 });
      for (const value of [7, 8, 9, 6]) {
        await write(screen.getByRole("spinbutton"), String(value));
        await waitFor(() => {
          expect(backend.current).toEqual({ border_width: value });
        });
        expect(screen.getByText(/Default:/).textContent).toContain("8");
      }
    });
  });
});

describe("Given a number with a decimal point", () => {
  const share = describeSetting("curve", { kind: "number", isWhole: false, smallest: -5, largest: 5 });

  describe("When the arrow keys are pressed", () => {
    test("Then each press is a small step, and only the last number gets into the file", async () => {
      const { backend, openFile } = await showPage([share], { curve: 0.31 });
      const field = screen.getByRole<HTMLInputElement>("spinbutton");
      await fireEvent.keyDown(field, { key: "ArrowUp" });
      await fireEvent.keyDown(field, { key: "ArrowUp" });
      expect(field.value).toBe("0.33");
      expect(backend.current).toEqual({ curve: 0.31 });

      await fireEvent.keyUp(field, { key: "ArrowUp" });

      await waitFor(() => {
        expect(backend.current).toEqual({ curve: 0.33 });
      });
      await openFile.undo();
      await waitFor(() => {
        expect(field.value).toBe("0.31");
      });
    });
  });

  describe("When Shift is held too", () => {
    test("Then the step is ten times as large", async () => {
      const { backend } = await showPage([share], { curve: 0.31 });
      const field = screen.getByRole<HTMLInputElement>("spinbutton");
      await fireEvent.keyDown(field, { key: "ArrowDown", shiftKey: true });
      await fireEvent.keyUp(field, { key: "ArrowDown" });
      await waitFor(() => {
        expect(backend.current).toEqual({ curve: 0.21 });
      });
    });
  });

  describe("When an arrow in the field is held", () => {
    test("Then the number goes on until the arrow is let go", async () => {
      const { backend } = await showPage([share], { curve: 0.31 });
      const field = screen.getByRole<HTMLInputElement>("spinbutton");
      const [up] = field.parentElement?.querySelectorAll("button") ?? [];
      if (!up) throw new Error("There is no arrow.");
      await fireEvent.pointerDown(up, { button: 0 });
      expect(field.value).toBe("0.32");
      await waitFor(() => {
        expect(Number(field.value)).toBeGreaterThan(0.33);
      });
      expect(backend.current).toEqual({ curve: 0.31 });

      await fireEvent.pointerUp(window);

      const reached = Number(field.value);
      await waitFor(() => {
        expect(backend.current).toEqual({ curve: reached });
      });
    });
  });

  describe("When an arrow follows a number that was only just written", () => {
    test("Then the step starts there", async () => {
      const { backend } = await showPage([share], { curve: 0.31 });
      const field = screen.getByRole<HTMLInputElement>("spinbutton");
      field.value = "0.7";
      await fireEvent.keyDown(field, { key: "ArrowUp" });
      await fireEvent.keyUp(field, { key: "ArrowUp" });
      await waitFor(() => {
        expect(backend.current).toEqual({ curve: 0.71 });
      });
    });
  });
});

describe("Given a duration in milliseconds", () => {
  describe("When an arrow key is pressed", () => {
    test("Then the step is large enough to notice", async () => {
      const { backend } = await showPage([describeSetting("duration", WHOLE)], { duration: 250 });
      const field = screen.getByRole("spinbutton");
      await fireEvent.keyDown(field, { key: "ArrowUp" });
      await fireEvent.keyUp(field, { key: "ArrowUp" });
      await waitFor(() => {
        expect(backend.current).toEqual({ duration: 260 });
      });
    });
  });
});

describe("Given a switch, a choice and a colour", () => {
  const settings = [
    describeSetting("border", { kind: "switch" }),
    describeSetting("layout", LAYOUT),
    describeSetting("single", { kind: "colour" }),
  ];

  describe("When each of them is changed", () => {
    test("Then the file has the new values", async () => {
      const { backend } = await showPage(settings, { single: "#ff000080" });
      await fireEvent.click(screen.getByRole("switch", { name: "Border" }));
      await write(screen.getByRole("combobox", { name: "Layout" }), "2");
      const [picker] = screen.getAllByLabelText("Single");
      if (!picker) throw new Error("There is no colour picker.");
      await write(picker, "#00ff00");
      await waitFor(() => {
        expect(backend.current).toEqual({ border: true, layout: "Rows", single: "#00ff0080" });
      });
      expect(await screen.findByText("Windows as Rows")).toBeTruthy();
    });
  });

  describe("When the file has a choice that komorebi doesn't know", () => {
    test("Then it is shown as it is", async () => {
      await showPage(settings, { layout: "Spiral" });
      expect(screen.getByRole("combobox", { name: "Layout" }).textContent).toContain('"Spiral"');
    });
  });

  describe("When a colour is written that komorebi can't read", () => {
    test("Then the field says how to write it", async () => {
      const { backend } = await showPage(settings);
      await write(screen.getByRole("textbox", { name: "Single" }), "red");
      expect(screen.getByRole("alert").textContent).toBe("Write # and 3, 6 or 8 digits from 0 to f.");
      expect(backend.current).toEqual({});
    });
  });
});

describe("Given a list", () => {
  const programs = describeSetting("programs", { kind: "list", fewest: null, most: 2, item: { kind: "text" } });

  describe("When values are added, written and removed", () => {
    test("Then the file has the same list, and the list has its limit", async () => {
      const { backend } = await showPage([programs], { programs: ["a.exe"] });
      await fireEvent.click(screen.getByRole("button", { name: "Add" }));
      await write(await screen.findByRole("textbox", { name: "Programs Number 2" }), "b.exe");
      await waitFor(() => {
        expect(backend.current).toEqual({ programs: ["a.exe", "b.exe"] });
      });
      expect(screen.queryByRole("button", { name: "Add" })).toBeNull();

      await fireEvent.click(screen.getByRole("button", { name: "Remove number 1" }));

      await waitFor(() => {
        expect(backend.current).toEqual({ programs: ["b.exe"] });
      });
    });
  });
});

describe("Given values with names", () => {
  const rules = describeSetting("rules", { kind: "map", hasNumbersAsNames: true, item: LAYOUT });

  describe("When one is added", () => {
    test("Then only a new number is taken as its name", async () => {
      const { backend } = await showPage([rules], { rules: { "1": "Rows" } });
      const field = screen.getByRole("textbox", { name: "Rules Add a number" });
      await write(field, "many");
      expect(screen.getByRole("alert").textContent).toBe("Write a whole number.");
      await write(field, "1");
      expect(screen.getByRole("alert").textContent).toBe("This name is already there.");

      await write(field, "3");

      await waitFor(() => {
        expect(backend.current).toEqual({ rules: { "1": "Rows", "3": "BSP" } });
      });
    });
  });
});

describe("Given a group that the file doesn't have", () => {
  describe("When one of its settings is changed", () => {
    test("Then the group is added with everything it needs", async () => {
      const { backend } = await showPage([describeSetting("offset", EDGES)]);
      await write(screen.getByRole("spinbutton", { name: "Top" }), "30");
      await waitFor(() => {
        expect(backend.current).toEqual({ offset: { left: 0, top: 30 } });
      });
    });
  });
});

describe("Given a setting with several kinds of values", () => {
  describe("When another kind is chosen", () => {
    test("Then the file has a value of this kind, and its fields are shown", async () => {
      const { backend } = await showPage([describeSetting("theme", THEME)], { theme: { palette: "Soft", name: "a" } });
      expect(screen.getByRole<HTMLInputElement>("textbox", { name: "Name" }).value).toBe("a");

      await write(screen.getByRole("combobox", { name: "Theme" }), "1");

      await waitFor(() => {
        expect(backend.current).toEqual({ theme: { palette: "Own", colour: "#808080" } });
      });
      expect(await screen.findByRole("textbox", { name: "Colour" })).toBeTruthy();
    });
  });
});

describe("Given a setting that Dapple doesn't understand", () => {
  const strange = describeSetting("strange", { kind: "other" });

  describe("When something is written that is no JSON", () => {
    test("Then the field says so, until the value changes in another way", async () => {
      const { backend, openFile } = await showPage([strange], { strange: 1 });
      const field = screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Strange" });
      await write(field, "[1, 2]");
      await waitFor(() => {
        expect(backend.current).toEqual({ strange: [1, 2] });
      });

      await write(field, "[1,");
      expect(screen.getByRole("alert").textContent).toBe("This is no JSON. Texts need quotation marks.");
      expect(backend.current).toEqual({ strange: [1, 2] });

      await openFile.undo();
      await waitFor(() => {
        expect(field.value).toBe("1");
      });
      expect(screen.queryByRole("alert")).toBeNull();
    });
  });
});

describe("Given an outdated setting", () => {
  const old = describeSetting("old_name", WHOLE, { isOutdated: true });

  describe("When the page is shown", () => {
    test("Then it is there with a warning only if the file has it", async () => {
      await showPage([old, describeSetting("other", WHOLE)]);
      expect(screen.queryByText("Old name")).toBeNull();
      await showPage([old, describeSetting("other", WHOLE)], { old_name: 1 });
      expect(screen.getByText("Old name")).toBeTruthy();
      expect(screen.getByText("komorebi calls this setting outdated.")).toBeTruthy();
    });
  });
});

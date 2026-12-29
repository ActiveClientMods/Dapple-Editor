import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import type { JsonObject } from "../../../../src/settings/values";
import { FakeBackend } from "../../support/fake-backend";
import { describeSetting, WHOLE } from "../../support/settings";
import { startApp } from "../../support/start-app";

const RULES = describeSetting("ignore_rules", {
  kind: "list",
  fewest: null,
  most: null,
  item: { kind: "group", refusesOthers: false, settings: [describeSetting("id", { kind: "text" })] },
});

/** What is in the file. */
const SAVED: JsonObject = { border_width: 4, border_offset: 1, ignore_rules: [{ id: "a.exe" }, { id: "b.exe" }] };

/**
 * Starts the app, changes both numbers and opens the review.
 *
 * @param prepare - Changes what the Rust part answers.
 * @returns The stand-in for the Rust part.
 */
async function review(prepare: (backend: FakeBackend) => void = () => undefined): Promise<FakeBackend> {
  const settings = [describeSetting("border_width", WHOLE), describeSetting("border_offset", WHOLE), RULES];
  const backend = new FakeBackend(SAVED, settings);
  prepare(backend);
  await startApp(backend);
  await fireEvent.click(await screen.findByRole("button", { name: "Borders" }));
  await fireEvent.change(screen.getByRole("spinbutton", { name: "Border width" }), { target: { value: "7" } });
  await fireEvent.change(screen.getByRole("spinbutton", { name: "Border offset" }), { target: { value: "3" } });
  await fireEvent.click(await screen.findByRole("button", { name: "Review 2 changes" }));
  await screen.findByRole("heading", { name: "Review", level: 1 });
  return backend;
}

describe("Given two changes", () => {
  describe("When they are reviewed", () => {
    test("Then both values of each and the lines are shown", async () => {
      await review();
      const width = screen.getByText("border_width").closest("li");
      if (!width) throw new Error("The change is not in the list.");
      expect(within(width).getByText("4")).toBeTruthy();
      expect(within(width).getByText("7")).toBeTruthy();
      expect((await screen.findByRole("region", { name: "Lines that change" })).textContent).toContain("Added:");
    });
  });

  describe("When one is discarded", () => {
    test("Then only the other one waits, and the focus moves on to it", async () => {
      const backend = await review();
      await fireEvent.click(screen.getByRole("button", { name: "Discard: Border width" }));
      expect(document.activeElement).toBe(screen.getByRole("button", { name: "Discard: Border offset" }));
      expect(await screen.findByRole("button", { name: "Review 1 change" })).toBeTruthy();
      expect(backend.current).toEqual({ ...SAVED, border_offset: 3 });
    });
  });

  describe("When the setting of one is asked for", () => {
    test("Then its page is open and the field has the focus", async () => {
      await review();
      await fireEvent.click(screen.getByRole("button", { name: "Show: Border offset" }));
      const field = await screen.findByRole("spinbutton", { name: "Border offset" });
      expect(document.activeElement).toBe(field);
      expect(field.closest("[data-target]")?.textContent).toContain("border_offset");
    });
  });

  describe("When they are saved", () => {
    test("Then the disk has them, and nothing waits", async () => {
      const backend = await review();
      await fireEvent.click(screen.getByRole("button", { name: "Save" }));
      expect(await screen.findByText("Saved.")).toBeTruthy();
      expect(backend.disk).toEqual({ ...SAVED, border_width: 7, border_offset: 3 });
      expect(screen.getByText("No change waits to be saved.")).toBeTruthy();
      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Save" }).getAttribute("aria-disabled")).toBe("true");
      });
    });
  });
});

describe("Given a problem deep in a list", () => {
  /** A new problem with the second rule, and an old one. */
  const problems = [
    { path: ["ignore_rules", 1, "id"], place: "ignore_rules[1].id", message: "It is empty.", isNew: true },
    { path: ["border_width"], place: "border_width", message: "It is odd.", isNew: false },
  ];

  describe("When the user saves with the keyboard from another page", () => {
    test("Then nothing is saved, and the review says what stops it and what doesn't", async () => {
      const backend = await review((backend) => {
        backend.problems = problems;
      });
      await fireEvent.click(screen.getByRole("button", { name: "Rules" }));
      await fireEvent.keyDown(document.body, { key: "s", ctrlKey: true });
      expect(await screen.findByRole("heading", { name: "This stops saving" })).toBeTruthy();
      expect(screen.getByRole("alert").textContent.trim()).toBe("It is empty.");
      expect(screen.getByRole("heading", { name: "This was in the file before and doesn't stop saving" })).toBeTruthy();
      expect(backend.disk).toEqual(SAVED);
    });
  });

  describe("When its setting is asked for", () => {
    test("Then everything around it is open", async () => {
      await review((backend) => {
        backend.problems = problems;
      });
      await fireEvent.click(await screen.findByRole("button", { name: "Show: Text" }));
      const field = await screen.findByRole<HTMLInputElement>("textbox", { name: "Text" });
      expect(field.value).toBe("b.exe");
      expect(document.activeElement).toBe(field);
    });
  });
});

describe("Given a number that is written but not finished", () => {
  describe("When the user presses Ctrl+S in its field", () => {
    test("Then it is saved, and the field keeps the focus", async () => {
      const backend = new FakeBackend(SAVED, [describeSetting("border_width", WHOLE)]);
      await startApp(backend);
      await fireEvent.click(await screen.findByRole("button", { name: "Borders" }));
      const field = screen.getByRole<HTMLInputElement>("spinbutton", { name: "Border width" });
      field.focus();
      field.value = "9";
      // The browser does this when a changed field is left
      field.addEventListener("blur", () => field.dispatchEvent(new Event("change", { bubbles: true })), { once: true });

      await fireEvent.keyDown(field, { key: "s", ctrlKey: true });

      await waitFor(() => {
        expect(backend.disk).toEqual({ ...SAVED, border_width: 9 });
      });
      expect(document.activeElement).toBe(field);
    });
  });
});

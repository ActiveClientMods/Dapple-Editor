import { describe, expect, mock, test } from "bun:test";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { fail } from "../../support/fail";
import { FakeBackend } from "../../support/fake-backend";
import { startApp } from "../../support/start-app";

/**
 * Starts the app and opens the page with the text of the file.
 *
 * @param replaced - What the Rust part does instead.
 * @returns A promise that is done when the page is there.
 */
async function openPage(replaced: Partial<FakeBackend>): Promise<void> {
  const backend = Object.assign(new FakeBackend({ border: "yes", widht: 4 }), replaced);
  const { content, path } = backend.view();
  backend.findSettings = () => Promise.resolve({ path, content, text: '{\n  "border": "yes",\n  "widht": 4\n}' });
  await startApp(backend);
  await fireEvent.click(await screen.findByRole("button", { name: "Settings file" }));
}

describe("Given a file with a problem and a name that nobody knows", () => {
  describe("When its page is opened", () => {
    test("Then both are listed, their lines are marked, and each leads to its line", async () => {
      const findings = [
        { line: 2, path: ["border"], place: "border", message: "It has to be true or false.", isProblem: true },
        { line: 3, path: ["widht"], place: "widht", message: "It has no effect.", isProblem: false },
      ];
      await openPage({ check: { version: "0.1.41", findings } });

      expect(await screen.findByText(/^1 problem and 1 hint\./)).toBeTruthy();
      expect(screen.getAllByRole("mark").map((line) => line.textContent.trim())).toEqual([
        '"border": "yes",',
        '"widht": 4',
      ]);

      const line = screen.getAllByRole("mark")[1]?.closest<HTMLElement>("[data-line]");
      if (!line) throw new Error("The line isn't there.");
      const scroll = mock();
      line.scrollIntoView = scroll;
      await fireEvent.click(screen.getByRole("button", { name: /Line 3 widht/ }));
      await waitFor(() => {
        expect(scroll).toHaveBeenCalledTimes(1);
      });
    });
  });
});

describe("Given a file without a problem", () => {
  describe("When its page is opened", () => {
    test("Then it says so, and with which version it was checked", async () => {
      await openPage({});
      expect(await screen.findByText("Everything in the file fits komorebi 0.1.41.")).toBeTruthy();
    });
  });
});

describe("Given a komorebi that doesn't answer", () => {
  describe("When the page is opened", () => {
    test("Then the reason is shown, and the text too", async () => {
      await openPage({ checkSettings: () => fail("komorebi doesn't answer.") });
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("komorebi doesn't answer.");
      expect(screen.getByRole("region").textContent).toContain('"widht": 4');
    });
  });
});

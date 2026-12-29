import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import type { JsonValue } from "../../../../src/backend/generated/serde_json/JsonValue";
import { describeSetting, RULE } from "../../support/settings";
import { type ShownPage, showPage } from "../../support/show-page";

const player = { kind: "Exe", id: "a.exe", matching_strategy: "Equals" };
const dialog = { kind: "Title", id: "Open", matching_strategy: "Contains" };

/**
 * Shows a page with one list of rules.
 *
 * @param rules - The rules in the file.
 * @returns What is behind the page.
 */
function showRules(rules: JsonValue[]): Promise<ShownPage> {
  const kind = { kind: "list", item: RULE, fewest: null, most: null } as const;
  return showPage([describeSetting("ignore_rules", kind)], { ignore_rules: rules });
}

/**
 * Waits until the file has the rules.
 *
 * @param page - What is behind the page.
 * @param rules - The rules.
 */
async function expectRules({ backend }: ShownPage, rules: JsonValue[]): Promise<void> {
  await waitFor(() => {
    expect(backend.current).toEqual({ ignore_rules: rules });
  });
}

/**
 * Clicks a button.
 *
 * @param name - Its name.
 */
async function click(name: string | RegExp): Promise<void> {
  await fireEvent.click(await screen.findByRole("button", { name }));
}

/**
 * Writes into the only field for a text.
 *
 * @param value - The text.
 */
async function writeText(value: string): Promise<void> {
  const field = screen.getByRole("textbox", { name: "Text" });
  await fireEvent.input(field, { target: { value } });
  await fireEvent.change(field, { target: { value } });
}

describe("Given a list of rules", () => {
  describe("When it is shown", () => {
    test("Then each rule is a sentence, and one with another form is still there", async () => {
      await showRules([player, [player, dialog], "strange"]);
      // The names of the buttons would hide a missing space
      const sentences = [...document.querySelectorAll("li li [aria-expanded]")].map((button) =>
        button.textContent.trim().replaceAll(/\s+/g, " "),
      );
      expect(sentences).toEqual(["Program is a.exe", "Program is a.exe and title contains Open", "strange"]);
    });
  });

  describe("When a rule is added", () => {
    test("Then it is only in the file once it has a text", async () => {
      const page = await showRules([player]);
      await click("Add rule");
      const add = screen.getByRole("button", { name: "Add" });
      expect(add.getAttribute("aria-disabled")).toBe("true");
      await fireEvent.click(add);
      expect(page.backend.current).toEqual({ ignore_rules: [player] });

      await fireEvent.change(screen.getByRole("combobox", { name: "What is compared" }), { target: { value: "1" } });
      await fireEvent.change(screen.getByRole("combobox", { name: "How it is compared" }), { target: { value: "2" } });
      await writeText("Open");
      await click("Add");

      await expectRules(page, [player, dialog]);
      await waitFor(() => {
        expect(document.activeElement?.textContent.trim()).toBe("Add rule");
      });
    });

    test("Then cancelling leaves the file as it is", async () => {
      const page = await showRules([player]);
      await click("Add rule");
      await writeText("b.exe");
      await click("Cancel");
      expect(await screen.findByRole("button", { name: "Add rule" })).toBeTruthy();
      expect(page.backend.current).toEqual({ ignore_rules: [player] });
    });
  });

  describe("When a rule is changed", () => {
    test("Then only this part differs, and what Dapple doesn't know stays", async () => {
      const page = await showRules([{ ...player, note: "mine" }]);
      await click("Program is a.exe");
      await writeText("b.exe");
      await expectRules(page, [{ ...player, note: "mine", id: "b.exe" }]);
    });

    test("Then an empty text is refused", async () => {
      const page = await showRules([player]);
      await click("Program is a.exe");
      await writeText("");
      expect(screen.getByRole("alert").textContent).toBe("Write a text to compare with.");
      expect(page.backend.current).toEqual({ ignore_rules: [player] });
    });
  });

  describe("When a rule gets another condition and loses one", () => {
    test("Then it becomes a list, and the last condition can't be removed", async () => {
      const page = await showRules([player]);
      await click("Program is a.exe");
      expect(screen.queryByRole("button", { name: "Remove condition 1" })).toBeNull();
      await click("Add condition");
      const field = screen.getAllByRole("textbox", { name: "Text" }).at(-1);
      if (!field) throw new Error("There is no field for the new condition.");
      await fireEvent.input(field, { target: { value: "b.exe" } });
      await click("Add");
      await expectRules(page, [[player, { ...player, id: "b.exe" }]]);

      await click("Remove condition 1");

      await expectRules(page, [[{ ...player, id: "b.exe" }]]);
      await waitFor(() => {
        expect(screen.queryByRole("button", { name: /^Remove condition/ })).toBeNull();
      });
    });
  });

  describe("When a rule is removed", () => {
    test("Then the others stay", async () => {
      const page = await showRules([player, dialog]);
      await click("Remove rule 1");
      await expectRules(page, [dialog]);
      expect(await screen.findByRole("button", { name: "Title contains Open" })).toBeTruthy();
    });

    test("Then the focus goes to what is next to it", async () => {
      await showRules([player, dialog]);
      for (const [name, next] of [
        ["Remove rule 2", "Remove rule 1"],
        ["Remove rule 1", "Add rule"],
      ] as const) {
        screen.getByRole("button", { name }).focus();
        await click(name);
        await waitFor(() => {
          expect(document.activeElement).toBe(screen.getByRole("button", { name: next }));
        });
      }
    });
  });
});

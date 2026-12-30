import { describe, expect, test } from "bun:test";
import { fireEvent, screen } from "@testing-library/svelte";
import { FakeBackend } from "../../support/fake-backend";
import { describeSetting, WHOLE } from "../../support/settings";
import { startApp } from "../../support/start-app";
import { inventThemes } from "../../support/themes";

/**
 * Opens a page of the app.
 *
 * @param page - The title of the page.
 * @param saved - What is in the file.
 */
async function open(page: string, saved: ConstructorParameters<typeof FakeBackend>[0]): Promise<void> {
  const settings = [
    describeSetting("border_width", WHOLE, { default: 8 }),
    describeSetting("border_offset", WHOLE, { default: -1 }),
    describeSetting("theme", inventThemes()),
  ];
  await startApp(new FakeBackend(saved, settings));
  await fireEvent.click(await screen.findByRole("button", { name: page }));
}

/**
 * Finds the colours of all borders in the picture.
 *
 * @returns The colours from the back to the front.
 */
function borderColours(): string[] {
  return [...document.querySelectorAll<HTMLElement>(".border")].map((one) => one.style.getPropertyValue("--colour"));
}

describe("Given the page with the borders", () => {
  describe("When something else gets the focus in the preview", () => {
    test("Then the border has its colour", async () => {
      await open("Borders", { border_colours: { monocle: "#abcdef" } });
      expect(borderColours()).toEqual(["#42a5f5", "#808080"]);
      await fireEvent.click(screen.getByRole("radio", { name: "Monocle" }));
      expect(borderColours()).toEqual(["#abcdef"]);
    });
  });

  describe("When the offset is larger than the width", () => {
    test("Then a sentence says that nothing can be seen", async () => {
      await open("Borders", { border_width: 4 });
      expect(screen.queryByText(/no border can be seen/)).toBeNull();
      await fireEvent.change(screen.getByRole("spinbutton", { name: "Border offset" }), { target: { value: "9" } });
      expect(await screen.findByText("With this width and offset, no border can be seen.")).toBeTruthy();
    });
  });
});

describe("Given a theme that komorebi only names", () => {
  describe("When its page is opened", () => {
    test("Then the preview admits that it has no colours", async () => {
      await open("Theme", { theme: { palette: "Base16", name: "Quiet" } });
      expect(screen.getByText(/^komorebi doesn't tell the colours of this theme/)).toBeTruthy();
    });
  });
});

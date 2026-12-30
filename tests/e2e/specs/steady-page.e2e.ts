import { $, browser, expect } from "@wdio/globals";

/** The places of all rows, fields and buttons, one text for each. */
type Places = readonly string[];

/**
 * Finds out where everything is that can be used.
 *
 * @returns The places. The round arrows are left out, as they come and go in a place of their own.
 */
function readPlaces(): Promise<Places> {
  return browser.execute(() => {
    const parts = "main:not([hidden]) :is(li, input, [role=switch]), footer button, nav button";
    return Array.from(document.querySelectorAll(parts), (part) => {
      const { x, y, width, height } = part.getBoundingClientRect();
      return `${part.tagName} ${[x, y, width, height].map(Math.round).join(" ")}`;
    });
  });
}

/**
 * Clicks the upper or lower arrow of the border width once.
 *
 * @param index - 0 for the upper one, 1 for the lower one.
 * @returns A promise that is done after the click.
 */
function step(index: 0 | 1): Promise<void> {
  return browser.execute((which) => {
    const row = [...document.querySelectorAll("li")].find(
      (one) => one.querySelector("code")?.textContent === "border_width",
    );
    const arrow = row?.querySelector("input")?.parentElement?.querySelectorAll("button")[which];
    if (!arrow) throw new Error("The border width has no arrows.");
    arrow.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, button: 0 }));
    window.dispatchEvent(new PointerEvent("pointerup"));
  }, index);
}

/**
 * Waits until the border width is a number. It is 4 in the file, and its default is 8.
 *
 * @param value - The number.
 */
async function expectWidth(value: string): Promise<void> {
  await expect($("//li[.//code='border_width']//input")).toHaveValue(value);
}

describe("Given the page with the borders", () => {
  let places: Places;

  before(async () => {
    await $("nav").$("button=Borders").click();
    await expectWidth("4");
    places = await readPlaces();
  });

  after(async () => {
    const undo = $("aria/Undo (Ctrl+Z)");
    while ((await undo.getAttribute("aria-disabled")) !== "true") await undo.click();
  });

  describe("When the arrows of a number go past the saved value and the default", () => {
    it("Then nothing on the page moves", async () => {
      const clicks: [0 | 1, string][] = [
        [1, "3"],
        [0, "4"],
        [0, "5"],
        [0, "6"],
        [0, "7"],
        [0, "8"],
        [0, "9"],
      ];
      for (const [arrow, value] of clicks) {
        await step(arrow);
        await expectWidth(value);
        await expect($("footer").$(value === "4" ? "button=Review" : "button=Review 1 change")).toExist();
        expect(await readPlaces()).toEqual(places);
      }
    });
  });

  describe("When a switch is turned off and on again", () => {
    it("Then nothing on the page moves", async () => {
      const border = $("//li[.//code='border']//*[@role='switch']");
      for (const isOn of ["false", "true"]) {
        // The click of the driver would scroll to the switch first
        await browser.execute(() => {
          document.querySelector<HTMLElement>("main:not([hidden]) [role=switch]")?.click();
        });
        await expect(border).toHaveAttribute("aria-checked", isOn);
        expect(await readPlaces()).toEqual(places);
      }
    });
  });
});

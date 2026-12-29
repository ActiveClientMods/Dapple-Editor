import { $, browser, expect } from "@wdio/globals";

/**
 * Writes the width of the border into its field and leaves the field.
 *
 * @param width - The width.
 */
export async function writeBorderWidth(width: number): Promise<void> {
  await $("nav").$("button*=Borders").click();
  await $("//li[.//code='border_width']//input").setValue(String(width));
  await browser.keys("Tab");
}

/**
 * Waits until as many changes wait to be saved.
 *
 * @param text - The text of the button that leads to the review.
 */
export async function expectReview(text: string): Promise<void> {
  await expect($(`button=${text}`)).toBeDisplayed();
}

/**
 * Chooses an entry of a menu. The menu itself belongs to Windows, and the test driver can't click in it.
 *
 * @param name - The name of the setting in the file.
 * @param text - The text of the entry.
 */
export async function choose(name: string, text: string): Promise<void> {
  const menu = await $(`//code[.='${name}']/ancestor::li[1]//select`);
  await browser.execute(
    (select, entry) => {
      const option = [...select.options].find((one) => one.text === entry);
      if (!option) throw new Error("The menu has no such entry.");
      select.value = option.value;
      select.dispatchEvent(new Event("change", { bubbles: true }));
    },
    menu as unknown as HTMLSelectElement,
    text,
  );
}

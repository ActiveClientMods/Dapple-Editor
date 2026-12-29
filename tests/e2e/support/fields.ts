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

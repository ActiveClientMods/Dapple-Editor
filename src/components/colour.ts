/** A colour that komorebi reads: 3, 6 or 8 digits. */
const HEX = /^#(?:[\da-f]{3}|[\da-f]{6}|[\da-f]{8})$/i;

/**
 * Tells whether komorebi can read a colour.
 *
 * @param text - The text.
 * @returns Whether it is `#` with 3, 6 or 8 digits.
 */
export function isHex(text: string): boolean {
  return HEX.test(text);
}

/**
 * Splits a colour into what the colour picker of the browser knows and the rest.
 *
 * @param text - The colour.
 * @returns Six digits, and those for the opacity if there are any. Something else becomes black.
 */
export function splitOpacity(text: string): { colour: string; opacity: string } {
  if (!isHex(text)) return { colour: "#000000", opacity: "" };
  if (text.length > 4) return { colour: text.slice(0, 7).toLowerCase(), opacity: text.slice(7) };
  return { colour: text.toLowerCase().replaceAll(/[\da-f]/g, "$&$&"), opacity: "" };
}

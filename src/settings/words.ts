import type { Kind } from "../backend/generated/Kind";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import type { Variant } from "../backend/generated/Variant";
import { isOwnCurve } from "./curves";

/** Short forms that would look wrong as words. */
const SHORT_FORMS: Readonly<Record<string, string>> = {
  fps: "Frames per second",
  id: "Text",
  r: "Red",
  g: "Green",
  b: "Blue",
};

/** The most characters of a value that is only mentioned. */
const LONGEST_MENTION = 60;

/**
 * Turns the name of a setting into words.
 *
 * @param name - The name in the settings file, such as `border_width`.
 * @returns The words, such as "Border width".
 */
export function toWords(name: string): string {
  const words = SHORT_FORMS[name] ?? name.replaceAll("_", " ").trim();
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/**
 * Splits a name such as `VerticalStack` into its words.
 *
 * @param name - The name of a value in the settings file.
 * @returns The words, such as "Vertical Stack".
 */
export function splitWords(name: string): string {
  return name.replaceAll(/(?<=[a-z])(?=[A-Z])/g, " ");
}

/**
 * Writes a single value as in the settings file, but a text without its quotes.
 *
 * @param value - The value.
 * @returns The text.
 */
export function toText(value: JsonValue): string {
  return typeof value === "string" ? value : JSON.stringify(value);
}

/**
 * Tells whether the names in a group are numbers of windows, from which on a value counts.
 *
 * @param group - The name of the group in the settings file.
 * @returns Whether they are. They could also be positions of monitors.
 */
export function countsWindows(group: string): boolean {
  return group.endsWith("_rules");
}

/**
 * Names an entry of a group whose names are numbers.
 *
 * @param group - The name of the group in the settings file.
 * @param number - The name of the entry.
 * @returns What it means, such as "From 3 windows on". Without a known meaning, it is just the number.
 */
export function nameEntry(group: string, number: string): string {
  if (!countsWindows(group)) return number;
  return number === "1" ? "From 1 window on" : `From ${number} windows on`;
}

/** A piece of an explanation. */
export interface Piece {
  /** The text. */
  readonly text: string;
  /** Whether it is something from the settings file or the program, and no usual word. */
  readonly isCode: boolean;
}

/**
 * Splits an explanation of komorebi at the marks for code. A line only stays a line of its own if it
 * starts a sentence or a point of a list.
 *
 * @param explanation - The text, with names in backticks.
 * @returns The pieces without the marks.
 */
export function toPieces(explanation: string): Piece[] {
  return explanation
    .replaceAll(/\[(`[^`]+`)\]/g, "$1")
    .replaceAll(/\s*\n\s*(?![\s\-A-Z])/g, " ")
    .split("`")
    .map((text, index) => ({ text, isCode: index % 2 === 1 }))
    .filter(({ text }) => text !== "");
}

/**
 * Mentions a value in a few characters.
 *
 * @param value - The value.
 * @returns Its text. A long one is cut.
 */
export function mention(value: JsonValue): string {
  const text = describeValue(value);
  return text.length > LONGEST_MENTION ? `${text.slice(0, LONGEST_MENTION)}…` : text;
}

/**
 * Writes a value as a short text. A name says more than everything around it.
 *
 * @param value - The value.
 * @returns The text, in its whole length.
 */
function describeValue(value: JsonValue): string {
  if (value === null) return "Nothing";
  if (typeof value === "boolean") return value ? "On" : "Off";
  if (typeof value === "number") return String(value);
  if (typeof value === "string") return value;
  if (Array.isArray(value)) return value.length === 0 ? "Empty" : value.map(describeValue).join(", ");
  for (const name of ["name", "id"]) if (typeof value[name] === "string" && value[name] !== "") return value[name];
  const parts = Object.entries(value).map(([name, one]) => `${toWords(name)}: ${describeValue(one)}`);
  return parts.length === 0 ? "Empty" : parts.join(", ");
}

/**
 * Says how much is in a list or a group.
 *
 * @param value - The list or the group.
 * @returns The number of its entries. For anything else the text is empty.
 */
export function countEntries(value: JsonValue): string {
  if (value === null || typeof value !== "object") return "";
  const count = Object.keys(value).length;
  if (count === 0) return "Empty";
  return count === 1 ? "1 entry" : `${count} entries`;
}

/** What a variant without a title is called. */
const VARIANTS: Readonly<Record<Kind["kind"], string>> = {
  switch: "On or off",
  number: "Number",
  text: "Text",
  path: "Path",
  colour: "Colour",
  choice: "Named",
  list: "List",
  map: "Group",
  group: "Group",
  variants: "Named",
  other: "Other",
};

/**
 * Tells whether a variant is a group that has the value of another variant once for each of its names.
 *
 * @param group - The variant that may be the group.
 * @param other - The other variant.
 * @returns Whether it is.
 */
function repeats({ kind: group }: Variant, { kind }: Variant): boolean {
  if (group.kind !== "group" || group.settings.length === 0) return false;
  return group.settings.every((setting) => JSON.stringify(setting.kind) === JSON.stringify(kind));
}

/**
 * Names the variants of a value.
 *
 * @param variants - The variants.
 * @returns For each one its title, or words for what it is.
 */
export function nameVariants(variants: readonly Variant[]): string[] {
  return variants.map((variant) => {
    if (variants.some((other) => repeats(variant, other))) return "One for each";
    if (variants.some((other) => repeats(other, variant))) return "One for all";
    if (isOwnCurve(variant.kind)) return "Own curve";
    return variant.title ? toWords(variant.title) : VARIANTS[variant.kind.kind];
  });
}

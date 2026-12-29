import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import { isObject } from "./values";

/**
 * Writes a colour as a text. komorebi also allows three numbers.
 *
 * @param value - The colour from the settings file.
 * @returns The text, such as `#5c8a64`, or the value as it is if it is no colour.
 */
export function toHex(value: JsonValue): string {
  if (typeof value === "string") return value;
  if (!isObject(value)) return JSON.stringify(value);
  const parts = [value["r"], value["g"], value["b"]];
  if (!parts.every((part) => typeof part === "number")) return JSON.stringify(value);
  return `#${parts.map((part) => Math.min(part, 255).toString(16).padStart(2, "0")).join("")}`;
}

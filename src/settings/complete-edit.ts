import type { Kind } from "../backend/generated/Kind";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import type { SettingsEdit } from "../backend/generated/SettingsEdit";
import { kindInside, startingValue } from "./kinds";
import { isObject, type SettingsPath } from "./values";

/**
 * Puts a value into another one. What is missing on the way gets the values it can't do without.
 *
 * @param kind - The kind of the outer value.
 * @param outer - The outer value, if there is one.
 * @param path - The way from the outer value to the new one.
 * @param value - The new value.
 * @returns A copy of the outer value with the new one in it.
 */
function put(kind: Kind, outer: JsonValue | undefined, path: SettingsPath, value: JsonValue): JsonValue {
  const [step, ...rest] = path;
  if (step === undefined) return value;
  const start = outer ?? startingValue(kind);
  const inside = (here: JsonValue | undefined) => put(kindInside(kind, start, step), here, rest, value);
  if (Array.isArray(start) && typeof step === "number") return start.with(step, inside(start[step]));
  const names = isObject(start) ? start : {};
  return { ...names, [step]: inside(names[step]) };
}

/**
 * Makes the change that gives a setting a value.
 *
 * If the group around the setting isn't in the file yet, the change adds the whole group, with
 * everything that komorebi needs in it. Otherwise it touches nothing but the setting.
 *
 * @param kind - The kind of the whole file.
 * @param current - The whole file.
 * @param path - The way to the setting.
 * @param value - The new value.
 * @returns The change.
 */
export function completeEdit(kind: Kind, current: JsonValue, path: SettingsPath, value: JsonValue): SettingsEdit {
  let around = kind;
  let here: JsonValue = current;
  for (const [index, step] of path.entries()) {
    const inside = kindInside(around, here, step);
    const next = Array.isArray(here) ? here[Number(step)] : isObject(here) ? here[step] : undefined;
    if (next === undefined || next === null) {
      return {
        kind: "set",
        path: path.slice(0, index + 1),
        value: put(inside, undefined, path.slice(index + 1), value),
      };
    }
    around = inside;
    here = next;
  }
  return { kind: "set", path: [...path], value };
}

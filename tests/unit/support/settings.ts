import type { Kind } from "../../../src/backend/generated/Kind";
import type { Setting } from "../../../src/backend/generated/Setting";

/** A number without a decimal point. */
export const WHOLE: Kind = { kind: "number", isWhole: true, smallest: -1000, largest: 1000 };

/** A part of a whole. */
export const SHARE: Kind = { kind: "number", isWhole: false, smallest: 0.1, largest: 0.9 };

/** One of the given values. */
export const LAYOUT: Kind = {
  kind: "choice",
  choices: ["Hidden", "BSP", "Rows"].map((value) => ({
    value,
    description: `Windows as ${value}`,
    isOutdated: value === "Hidden",
  })),
};

/**
 * Describes a setting.
 *
 * @param name - Its name.
 * @param kind - Its kind.
 * @param more - What is different from a plain optional setting.
 * @returns The description.
 */
export function describeSetting(name: string, kind: Kind, more: Partial<Setting> = {}): Setting {
  return {
    name,
    description: `About ${name}`,
    default: null,
    isOutdated: false,
    isRequired: false,
    acceptsNull: true,
    kind,
    ...more,
  };
}

/** Four distances that only make sense together. */
export const EDGES: Kind = {
  kind: "group",
  refusesOthers: false,
  settings: ["left", "top"].map((name) => describeSetting(name, WHOLE, { isRequired: true, acceptsNull: false })),
};

/** One of two themes. Each has a fixed name. */
export const THEME: Kind = {
  kind: "variants",
  variants: ["Soft", "Own"].map((title) => ({
    title,
    description: null,
    kind: {
      kind: "group",
      refusesOthers: false,
      settings: [
        describeSetting(
          "palette",
          { kind: "choice", choices: [{ value: title, description: null, isOutdated: false }] },
          { isRequired: true },
        ),
        describeSetting(
          title === "Own" ? "colour" : "name",
          { kind: title === "Own" ? "colour" : "text" },
          { isRequired: true },
        ),
      ],
    },
  })),
};

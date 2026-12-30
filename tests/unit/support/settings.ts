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

/**
 * Describes texts to choose from.
 *
 * @param values - The texts.
 * @returns The kind.
 */
function choiceOf(values: readonly string[]): Kind {
  return { kind: "choice", choices: values.map((value) => ({ value, description: null, isOutdated: false })) };
}

/** One thing that has to be true for a window. */
const CONDITION: Kind = {
  kind: "group",
  refusesOthers: false,
  settings: [
    describeSetting("kind", choiceOf(["Exe", "Title"]), { isRequired: true, acceptsNull: false }),
    describeSetting("id", { kind: "text" }, { isRequired: true, acceptsNull: false }),
    describeSetting("matching_strategy", choiceOf(["Legacy", "Equals", "Contains"])),
  ],
};

/** A rule for windows: one condition, or several in a list. */
export const RULE: Kind = {
  kind: "variants",
  variants: [
    { title: null, description: null, kind: CONDITION },
    { title: null, description: null, kind: { kind: "list", item: CONDITION, fewest: null, most: null } },
  ],
};

/**
 * Describes one value for each kind of animation.
 *
 * @param kind - The kind of the values.
 * @returns The group with them.
 */
export function forEach(kind: Kind): Kind {
  const settings = ["movement", "transparency"].map((name) => describeSetting(name, kind, { description: null }));
  return { kind: "group", refusesOthers: true, settings };
}

/**
 * Describes one value for all animations, or one for each kind of them.
 *
 * @param kind - The kind of the value.
 * @returns The variants.
 */
export function perKind(kind: Kind): Extract<Kind, { kind: "variants" }> {
  return {
    kind: "variants",
    variants: [forEach(kind), kind].map((one) => ({ title: null, description: null, kind: one })),
  };
}

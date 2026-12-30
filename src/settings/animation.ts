import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import { type Curve, type Handles, namedCurve, ownCurve, toHandles } from "./curves";
import { lookUp, toNumber } from "./defaults";
import { isObject, type SettingsPath } from "./values";

/** What komorebi can animate: windows that get another place, and windows that become transparent. */
export const ANIMATED = ["movement", "transparency"] as const;

/** One kind of animation. */
export type Animated = (typeof ANIMATED)[number];

/** How one kind of animation runs. */
export interface Animation {
  /** Whether it is on. */
  readonly isOn: boolean;
  /** How long it takes, in milliseconds. */
  readonly duration: number;
  /** How many pictures a second has. */
  readonly rate: number;
  /** How far it is at each moment. A curve that nobody measured is missing. */
  readonly curve: Curve | undefined;
  /** The handles, if it is an own curve. */
  readonly handles: Handles | undefined;
  /** The way to its style. It is the same for all animations, unless the file has one for each kind. */
  readonly stylePath: SettingsPath;
}

/**
 * Reads how komorebi animates something after its next start. `docs/animations.md` says how this was measured.
 *
 * @param whole - The whole settings file.
 * @param animated - What is animated.
 * @returns What komorebi uses, also for settings that the file doesn't have.
 */
export function readAnimation(whole: JsonValue, animated: Animated): Animation {
  const find = lookUp(whole, []);
  const defaults = lookUp({}, []);
  /**
   * Finds the value for what is animated. A kind that is left out has the default.
   *
   * @param name - The name of the setting.
   * @returns The value.
   */
  const valueOf = (name: string) => {
    const value = find("animation", name);
    return (value !== undefined && isObject(value) ? value[animated] : value) ?? defaults("animation", name);
  };
  const style = valueOf("style");
  const handles = toHandles(style);
  const inFile = find("animation", "style");
  return {
    isOn: valueOf("enabled") === true,
    duration: Math.max(0, toNumber(valueOf("duration")) ?? 0),
    rate: Math.max(1, toNumber(find("animation", "fps") ?? defaults("animation", "fps")) ?? 1),
    curve: handles ? ownCurve(handles) : typeof style === "string" ? namedCurve(style) : undefined,
    handles,
    stylePath: ["animation", "style", ...(inFile !== undefined && isObject(inFile) ? [animated] : [])],
  };
}

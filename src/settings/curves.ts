/**
 * How far an animation is at each moment. `docs/animations.md` says how this was measured.
 *
 * @packageDocumentation
 */
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";

/** Says how far an animation is. Both numbers go from 0 to 1. In between, the result can leave this range. */
export type Curve = (time: number) => number;

/** An own curve: the place of the first handle, then that of the second one, each with its time first. */
export type Handles = readonly [number, number, number, number];

/** How far a curve goes back before it starts. This makes 10 percent. */
const BACK = 1.70158;

/** The same for a curve that also does this at its end, where each half has less time. */
const BACK_TWICE = BACK * 1.525;

/** How much faster each bounce falls than the time runs. The highest one and three smaller ones fit into it. */
const BOUNCE = 2.75;

/** The bounces: when each one starts to count, where its lowest point is, and how far away from the end. */
const BOUNCES = [
  { until: 1 / BOUNCE, middle: 0, height: 0 },
  { until: 2 / BOUNCE, middle: 1.5 / BOUNCE, height: 1 / 4 },
  { until: 2.5 / BOUNCE, middle: 2.25 / BOUNCE, height: 1 / 16 },
  { until: Infinity, middle: 2.625 / BOUNCE, height: 1 / 64 },
] as const;

/**
 * Makes a curve that starts slowly and gets faster with a power of the time.
 *
 * @param exponent - The power.
 * @returns The curve.
 */
function power(exponent: number): Curve {
  return (time) => time ** exponent;
}

/**
 * Makes a curve that first goes back a little.
 *
 * @param amount - How far it goes back.
 * @returns The curve.
 */
function back(amount: number): Curve {
  return (time) => (amount + 1) * time ** 3 - amount * time ** 2;
}

/**
 * Makes a curve that swings before it leaves.
 *
 * @param period - How long one swing takes.
 * @returns The curve.
 */
function elastic(period: number): Curve {
  return (time) => {
    if (time === 0 || time === 1) return time;
    return -(2 ** (10 * time - 10)) * Math.sin(((time - 1 - period / 4) * 2 * Math.PI) / period);
  };
}

/**
 * Bounces like a ball, from its last small bounce to the fall.
 *
 * @param time - The time.
 * @returns How far it is.
 */
function bounce(time: number): number {
  const left = 1 - time;
  const { middle, height } = BOUNCES.find(({ until }) => left < until) ?? BOUNCES[3];
  return 1 - (BOUNCE ** 2 * (left - middle) ** 2 + (middle === 0 ? 0 : 1 - height));
}

/** What a named curve does at its start. Some do it differently when they also do it at their end. */
const STARTS: Readonly<Record<string, { readonly once: Curve; readonly twice?: Curve }>> = {
  Sine: { once: (time) => 1 - Math.cos((time * Math.PI) / 2) },
  Quad: { once: power(2) },
  Cubic: { once: power(3) },
  Quart: { once: power(4) },
  Quint: { once: power(5) },
  Expo: { once: (time) => (time === 0 ? 0 : 2 ** (10 * time - 10)) },
  Circ: { once: (time) => 1 - Math.sqrt(1 - time ** 2) },
  Back: { once: back(BACK), twice: back(BACK_TWICE) },
  Elastic: { once: elastic(0.3), twice: elastic(0.45) },
  Bounce: { once: bounce },
};

/** Curves that komorebi 0.1.41 draws in another way than their names say. The second one jumps back halfway. */
const MISTAKES: Readonly<Record<string, Curve>> = {
  EaseOutQuad: power(2),
  EaseInOutQuint: (time) => (time < 0.5 ? 16 * time ** 4 : 1 - (2 - 2 * time) ** 5 / 2),
};

/**
 * Finds the curve with a name.
 *
 * @param name - The name in the settings file, such as `EaseOutCubic`.
 * @returns The curve, or nothing if nobody measured it.
 */
export function namedCurve(name: string): Curve | undefined {
  if (name === "Linear") return (time) => time;
  if (MISTAKES[name]) return MISTAKES[name];
  const [, place, family = ""] = /^Ease(InOut|In|Out)([A-Z][a-z]+)$/.exec(name) ?? [];
  const start = STARTS[family];
  if (!start) return undefined;
  const { once, twice = once } = start;
  switch (place) {
    case "In":
      return once;
    case "Out":
      return (time) => 1 - once(1 - time);
    default:
      return (time) => (time < 0.5 ? twice(2 * time) / 2 : 1 - twice(2 - 2 * time) / 2);
  }
}

/**
 * Reads the numbers of an own curve.
 *
 * @param value - Any value.
 * @returns Its handles, or nothing if it is something else.
 */
export function toHandles(value: JsonValue | undefined): Handles | undefined {
  if (!Array.isArray(value) || value.length !== 4) return undefined;
  const [firstTime, first, secondTime, second] = value;
  if (typeof firstTime !== "number" || typeof first !== "number") return undefined;
  if (typeof secondTime !== "number" || typeof second !== "number") return undefined;
  return [firstTime, first, secondTime, second];
}

/**
 * Mixes the start, a handle and the end for one direction of an own curve.
 *
 * @param first - Where the first handle is in this direction.
 * @param second - Where the second one is.
 * @param part - How much of the line is drawn, from 0 to 1.
 * @returns Where the line is.
 */
function mix(first: number, second: number, part: number): number {
  const left = 1 - part;
  return 3 * left ** 2 * part * first + 3 * left * part ** 2 * second + part ** 3;
}

/** How often the search for a moment is halved. This is far more exact than any screen. */
const HALVINGS = 30;

/**
 * Makes the curve of two handles. It is the same as `cubic-bezier` in CSS.
 *
 * @param handles - The handles.
 * @returns The curve. There is none if a handle lies before the start or after the end, as komorebi then jumps around.
 */
export function ownCurve([firstTime, first, secondTime, second]: Handles): Curve | undefined {
  if ([firstTime, secondTime].some((time) => time < 0 || time > 1)) return undefined;
  return (time) => {
    if (time <= 0 || time >= 1) return Math.min(1, Math.max(0, time));
    let [from, to] = [0, 1];
    for (let count = 0; count < HALVINGS; count += 1) {
      const middle = (from + to) / 2;
      if (mix(firstTime, secondTime, middle) < time) from = middle;
      else to = middle;
    }
    return mix(first, second, from);
  };
}

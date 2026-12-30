<!-- A field for a number with its limits. Its arrows and the arrow keys go up and down in useful steps. -->
<script lang="ts">
  import { LARGE, takeSteps } from "./number-steps";
  import Stepper from "./Stepper.svelte";
  import TextField from "./TextField.svelte";

  /** What the field needs. */
  interface Props {
    /** The number. Without one, the field is empty. */
    value: number | undefined;
    /** The id of the element with its name. */
    labelledby: string;
    /** Whether it can't have a decimal point. */
    isWhole: boolean;
    /** The smallest number. */
    smallest: number | null;
    /** The largest number. */
    largest: number | null;
    /** How far one step goes. */
    step?: number;
    /** Called with a new number when the field is left, Enter is pressed or an arrow is let go. */
    onchange: (value: number) => void;
  }

  const { value, labelledby, isWhole, smallest, largest, step = isWhole ? 1 : 0.01, onchange }: Props = $props();

  /** Limits beyond this come from the computer and say nothing to a person. */
  const NO_LIMIT = 1_000_000_000;

  /** How many steps each key goes. */
  const KEYS: Readonly<Record<string, number>> = { ArrowUp: 1, ArrowDown: -1, PageUp: LARGE, PageDown: -LARGE };

  let input: HTMLInputElement | undefined;
  /** The number that the steps have reached. Only the last one is passed on, as one change. */
  let reached = $state<number>();
  let isStepping = false;

  // The new value has arrived, or another one from outside
  $effect(() => {
    if (value !== undefined && !isStepping) reached = undefined;
  });

  /**
   * Says why a text is no allowed number.
   *
   * @param text - The text in the field.
   * @returns The reason, or nothing if it is allowed.
   */
  function check(text: string): string | undefined {
    const number = Number(text);
    if (text.trim() === "" || Number.isNaN(number)) return "Write a number.";
    if (isWhole && !Number.isInteger(number)) return "Write a whole number.";
    if (smallest !== null && number < smallest) return `Write ${smallest} or more.`;
    if (largest !== null && number > largest) {
      return largest > NO_LIMIT ? "This number is too large." : `Write ${largest} or less.`;
    }
    return undefined;
  }

  /**
   * Goes on from what is in the field, also when it was only just written.
   *
   * @param count - How many steps to go.
   */
  function go(count: number): void {
    isStepping = true;
    reached = takeSteps(Number(input?.value ?? value ?? 0), step, count, { smallest, largest });
  }

  /** Passes on where the steps have ended. */
  function end(): void {
    if (!isStepping) return;
    isStepping = false;
    if (reached === value) reached = undefined;
    else if (reached !== undefined) onchange(reached);
  }

  /**
   * Makes the arrow keys take the same steps as the arrows.
   *
   * @param field - The element of the field.
   * @returns Ends it.
   */
  function listen(field: HTMLInputElement): () => void {
    input = field;
    const press = (event: KeyboardEvent) => {
      const count = KEYS[event.key];
      if (count === undefined || event.ctrlKey || event.altKey) return;
      event.preventDefault();
      go(event.shiftKey && Math.abs(count) === 1 ? count * LARGE : count);
    };
    field.addEventListener("keydown", press);
    field.addEventListener("keyup", end);
    field.addEventListener("blur", end);
    return () => {
      field.removeEventListener("keydown", press);
      field.removeEventListener("keyup", end);
      field.removeEventListener("blur", end);
    };
  }
</script>

<TextField
  type="number"
  value={(reached ?? value)?.toString()}
  {labelledby}
  placeholder="Not set"
  {check}
  attachment={listen}
  onchange={(text) => {
    onchange(Number(text));
  }}
>
  {#snippet after()}
    <Stepper
      onstep={(direction: 1 | -1, isLarge: boolean) => {
        go(isLarge ? direction * LARGE : direction);
      }}
      onend={end}
    />
  {/snippet}
</TextField>

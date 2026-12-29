<!-- A field for a number with its limits. -->
<script lang="ts">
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
    /** Called with a new number when the field is left or Enter is pressed. */
    onchange: (value: number) => void;
  }

  const { value, labelledby, isWhole, smallest, largest, onchange }: Props = $props();

  /** Limits beyond this come from the computer and say nothing to a person. */
  const NO_LIMIT = 1_000_000_000;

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
</script>

<TextField
  type="number"
  step={isWhole ? 1 : "any"}
  value={value?.toString()}
  {labelledby}
  {check}
  onchange={(text) => {
    onchange(Number(text));
  }}
/>

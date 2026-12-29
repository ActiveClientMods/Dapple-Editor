<!-- A slider for a number between two limits. -->
<script lang="ts">
  /** What the slider needs. */
  interface Props {
    /** The number. */
    value: number;
    /** The smallest number. */
    smallest: number;
    /** The largest number. */
    largest: number;
    /** How far one step goes. */
    step: number;
    /** The id of the element with its name. */
    labelledby: string;
    /** What the number means, for screen readers. */
    text: string;
    /** Called while it moves. */
    oninput?: (value: number) => void;
    /** Called when it is let go, and after each step with the keyboard. */
    onchange?: (value: number) => void;
  }

  const { value, smallest, largest, step, labelledby, text, oninput, onchange }: Props = $props();
</script>

<input
  type="range"
  min={smallest}
  max={largest}
  {step}
  {value}
  aria-labelledby={labelledby}
  aria-valuetext={text}
  oninput={(event) => oninput?.(Number(event.currentTarget.value))}
  onchange={(event) => onchange?.(Number(event.currentTarget.value))}
/>

<style>
  input {
    flex: 1 1 8rem;
    max-width: 20rem;
    padding: 0;
    border: 0;
    background: none;
    accent-color: var(--action);
  }

  input:hover {
    background: none;
  }
</style>

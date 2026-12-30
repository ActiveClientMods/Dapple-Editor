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
  style:--filled={`${((value - smallest) / (largest - smallest)) * 100}%`}
  aria-labelledby={labelledby}
  aria-valuetext={text}
  oninput={(event) => oninput?.(Number(event.currentTarget.value))}
  onchange={(event) => onchange?.(Number(event.currentTarget.value))}
/>

<style>
  input {
    flex: 1 1 6rem;
    max-width: 20rem;
    padding: 0;
    border: 0;
    background: none;
    appearance: none;
    cursor: pointer;
  }

  input:hover {
    background: none;
  }

  input::-webkit-slider-runnable-track {
    height: 0.25rem;
    border-radius: 0.125rem;
    background: linear-gradient(to right, var(--action) var(--filled), var(--control-rule) var(--filled));
  }

  input::-webkit-slider-thumb {
    width: 1rem;
    height: 1rem;
    margin-block-start: -0.375rem;
    border: 0.25rem solid var(--raised);
    border-radius: 50%;
    background: var(--action);
    box-shadow: 0 0 0 1px var(--control-rule);
    appearance: none;
  }

  input:hover::-webkit-slider-thumb {
    border-width: 0.1875rem;
  }
</style>

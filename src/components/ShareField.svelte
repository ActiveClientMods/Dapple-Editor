<!-- A field for a part of a whole, such as 0.3. It can be written or set with a slider. -->
<script lang="ts">
  import NumberField from "./NumberField.svelte";
  import Slider from "./Slider.svelte";

  /** What the field needs. */
  interface Props {
    /** The number. Without one, the field is empty. */
    value: number | undefined;
    /** The id of the element with its name. */
    labelledby: string;
    /** The smallest number. */
    smallest: number;
    /** The largest number. */
    largest: number;
    /** Called with a new number. */
    onchange: (value: number) => void;
  }

  const { value, labelledby, smallest, largest, onchange }: Props = $props();
  /** Where the slider is while it moves. */
  let moving = $state<number>();
  const shown = $derived(moving ?? value);
  const position = $derived(shown ?? smallest);
</script>

<div>
  <NumberField value={shown} {labelledby} isWhole={false} {smallest} {largest} {onchange} />
  <Slider
    value={position}
    {smallest}
    {largest}
    step={0.01}
    {labelledby}
    text={`${Math.round(position * 100)} percent`}
    oninput={(next: number) => {
      moving = next;
    }}
    onchange={(next: number) => {
      moving = undefined;
      onchange(next);
    }}
  />
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
  }

  div > :global(.field) {
    flex: 0 0 auto;
  }
</style>

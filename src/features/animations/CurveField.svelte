<!-- The four numbers of an own curve. The preview has the same as two handles to drag. -->
<script lang="ts">
  import NumberField from "../../components/NumberField.svelte";
  import type { Handles } from "../../settings/curves";

  /** What the field needs. */
  interface Props {
    /** The numbers. Without them, the fields are empty. */
    value: Handles | undefined;
    /** The id of the element with the name of the setting. */
    labelledby: string;
    /** Called with all four numbers. */
    onchange: (value: number[]) => void;
  }

  /** What each number is, and between which limits it can be. */
  const NUMBERS = [
    { name: "First handle, time", smallest: 0, largest: 1 },
    { name: "First handle, value", smallest: null, largest: null },
    { name: "Second handle, time", smallest: 0, largest: 1 },
    { name: "Second handle, value", smallest: null, largest: null },
  ] as const;

  const { value, labelledby, onchange }: Props = $props();
  const id = $props.id();
</script>

<div class="numbers" role="group" aria-labelledby={labelledby}>
  {#each NUMBERS as { name, ...limits }, index (name)}
    <div>
      <span id={`${id}-${index}`}>{name}</span>
      <NumberField
        value={value?.[index]}
        labelledby={`${id}-${index}`}
        isWhole={false}
        step={0.01}
        {...limits}
        onchange={(next: number) => {
          onchange((value ?? [0, 0, 1, 1]).map((old, position) => (position === index ? next : old)));
        }}
      />
    </div>
  {/each}
  <p>You can also drag the handles in the preview. A value below 0 or above 1 goes beyond the start or the end.</p>
</div>

<style>
  .numbers {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, var(--field)));
    gap: var(--space-3) var(--space-6);
  }

  .numbers div {
    display: grid;
    align-content: start;
    gap: var(--space-1);
  }

  span {
    color: var(--text-muted);
    font: var(--type-small);
  }

  p {
    grid-column: 1 / -1;
    max-width: var(--line-length);
    color: var(--text-muted);
    font: var(--type-small);
  }
</style>

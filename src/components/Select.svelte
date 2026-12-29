<!-- Chooses one of several values. What the chosen one means is written below it. -->
<script lang="ts">
  /** One of the values. */
  interface Option {
    /** Its text. */
    text: string;
    /** What it means. */
    description?: string | undefined;
  }

  /** What the field needs. */
  interface Props {
    /** The values. */
    options: readonly Option[];
    /** The position of the chosen one. With -1, none of them is chosen. */
    chosen: number;
    /** What is shown when none is chosen. */
    otherwise?: string;
    /** The id of the element with its name. */
    labelledby: string;
    /** Called with the position of another value. */
    onchange: (position: number) => void;
  }

  const { options, chosen, otherwise = "Not set", labelledby, onchange }: Props = $props();
  const description = $derived(options[chosen]?.description);
</script>

<span class="field">
  <select
    aria-labelledby={labelledby}
    value={chosen}
    onchange={(event) => {
      onchange(Number(event.currentTarget.value));
    }}
  >
    {#if chosen < 0}<option value={-1} disabled>{otherwise}</option>{/if}
    {#each options as option, position (position)}
      <option value={position}>{option.text}</option>
    {/each}
  </select>
  {#if description}<span class="description">{description}</span>{/if}
</span>

<style>
  .field {
    display: grid;
    gap: var(--space-1);
    min-width: 0;
  }

  .description {
    color: var(--text-muted);
    font: var(--type-small);
  }
</style>

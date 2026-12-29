<!-- Settings in the file that no connected monitor uses, for example those of a monitor at work. -->
<script lang="ts">
  import ChangeMark from "../../components/ChangeMark.svelte";

  /** What the list needs. */
  interface Props {
    /** The positions of the settings. Without any, there is no list. */
    indexes: readonly number[];
    /** The position that is chosen. */
    chosen: number;
    /** Tells whether the settings at a position were changed. */
    isChanged: (index: number) => boolean;
    /** Called with a position when it is chosen. */
    onchoose: (index: number) => void;
  }

  const { indexes, chosen, isChanged, onchoose }: Props = $props();
  const id = $props.id();
</script>

{#if indexes.length > 0}
  <div>
    <span {id}>Not connected:</span>
    <ul aria-labelledby={id}>
      {#each indexes as index (index)}
        <li>
          <button
            type="button"
            aria-pressed={index === chosen}
            onclick={() => {
              onchoose(index);
            }}
          >
            {#if isChanged(index)}<ChangeMark />{/if}
            Monitor {index + 1}
          </button>
        </li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  div,
  ul {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  div {
    color: var(--text-muted);
  }

  button {
    display: flex;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-3);
    border: 1px solid var(--control-rule);
    border-radius: var(--radius);
    background: var(--paper);
    color: var(--text);
  }

  button:hover {
    background: var(--hover);
  }

  [aria-pressed="true"] {
    border-color: var(--action);
    background: var(--selected);
  }
</style>

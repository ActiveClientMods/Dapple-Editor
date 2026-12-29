<!-- Where the user writes what they look for. Ctrl+F leads here. -->
<script lang="ts">
  import Search from "@lucide/svelte/icons/search";
  import X from "@lucide/svelte/icons/x";
  import IconButton from "../../components/IconButton.svelte";
  import type { Place } from "../../state/place.svelte";

  /** What the field needs. */
  interface Props {
    /** Holds the words. */
    place: Place;
    /** Called with Enter, to go to the first result. */
    onenter: () => void;
    /** Called with the arrow down, to go to the results. */
    ondown: () => void;
  }

  const { place, onenter, ondown }: Props = $props();
  let field = $state<HTMLInputElement>();

  /**
   * Listens for Ctrl+F.
   *
   * @param event - The key.
   */
  function listen(event: KeyboardEvent): void {
    if (!event.ctrlKey || event.altKey || event.shiftKey || event.key.toLowerCase() !== "f") return;
    event.preventDefault();
    field?.focus();
    field?.select();
  }

  /**
   * Listens for the keys that lead out of the field.
   *
   * @param event - The key.
   */
  function leave(event: KeyboardEvent): void {
    const steps: Readonly<Record<string, () => void>> = {
      Enter: onenter,
      ArrowDown: ondown,
      Escape: () => {
        place.query = "";
      },
    };
    const step = steps[event.key];
    if (!step) return;
    event.preventDefault();
    step();
  }
</script>

<svelte:window onkeydown={listen} />

<search>
  <Search size="1rem" aria-hidden="true" />
  <input
    bind:this={field}
    bind:value={place.query}
    type="search"
    aria-label="Search settings"
    placeholder="Search (Ctrl+F)"
    spellcheck="false"
    autocomplete="off"
    onkeydown={leave}
  />
  {#if place.query !== ""}
    <div>
      <IconButton
        icon={X}
        label="End the search (Esc)"
        onclick={() => {
          place.query = "";
          field?.focus();
        }}
      />
    </div>
  {/if}
</search>

<style>
  search {
    position: relative;
    display: grid;
  }

  search > :global(svg) {
    position: absolute;
    inset-block-start: calc(50% - 0.5rem);
    inset-inline-start: var(--space-3);
    color: var(--text-muted);
    pointer-events: none;
  }

  input {
    padding-inline: var(--space-8);
  }

  /* The browser's own cross has its own colour */
  input::-webkit-search-cancel-button {
    display: none;
  }

  div {
    position: absolute;
    inset-block: 0;
    inset-inline-end: 0;
    display: grid;
    align-items: center;
  }

  input::placeholder {
    color: var(--text-muted);
    opacity: 1;
  }
</style>

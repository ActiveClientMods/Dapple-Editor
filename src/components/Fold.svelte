<!-- Something that opens and closes. What is inside is only made while it is open. -->
<script lang="ts">
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import { type Snippet, untrack } from "svelte";

  /** What it needs. */
  interface Props {
    /** Whether it is open at first. */
    isOpen?: boolean;
    /** What is always visible, and opens and closes it. */
    title: Snippet;
    /** What is inside. */
    children: Snippet;
  }

  const { isOpen = false, title, children }: Props = $props();
  let isUnfolded = $state(untrack(() => isOpen));
</script>

<button
  type="button"
  aria-expanded={isUnfolded}
  onclick={() => {
    isUnfolded = !isUnfolded;
  }}
>
  <ChevronRight size="1rem" aria-hidden="true" />
  {@render title()}
</button>
{#if isUnfolded}<div>{@render children()}</div>{/if}

<style>
  button {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    min-width: 0;
    padding: var(--space-1) var(--space-2) var(--space-1) 0;
    border: 0;
    border-radius: var(--radius-inner);
    background: none;
    color: var(--text);
    text-align: start;
  }

  button:hover {
    background: var(--hover);
  }

  button > :global(svg) {
    flex-shrink: 0;
    align-self: center;
    transition: transform var(--fast) var(--ease);
  }

  [aria-expanded="true"] > :global(svg) {
    transform: rotate(90deg);
  }

  div {
    margin-inline-start: 0.4375rem;
    padding-inline-start: var(--space-4);
    border-inline-start: 1px solid var(--rule);
  }
</style>

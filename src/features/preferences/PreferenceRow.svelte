<!-- One preference: its name, what it does, and its field. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  /** What the row needs. */
  interface Props {
    /** Its name. */
    name: string;
    /** What it does. */
    explanation: string;
    /** Its field. It gets the id of the element with the name. */
    field: Snippet<[string]>;
  }

  const { name, explanation, field }: Props = $props();
  const id = $props.id();
</script>

<div class="row">
  <div class="label">
    <span class="name" {id}>{name}</span>
    <p>{explanation}</p>
  </div>
  {@render field(id)}
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-6);
    padding: var(--space-3) var(--space-4);
  }

  .row:not(:first-child) {
    border-block-start: 1px solid var(--rule);
  }

  .label {
    display: grid;
    flex: 1 1 16rem;
    gap: var(--space-1);
    max-width: var(--line-length);
  }

  .name {
    font: var(--type-control);
  }

  p {
    color: var(--text-muted);
  }
</style>

<!-- One change: the name of the setting, its place in the file, and both values. -->
<script lang="ts">
  import ArrowRight from "@lucide/svelte/icons/arrow-right";
  import type { SettingChange } from "../../backend/generated/SettingChange";
  import { describeValues, nameOf, writePath } from "../../settings/describe-change";

  /** What it shows. */
  interface Props {
    /** The change. */
    change: SettingChange;
  }

  const { change }: Props = $props();
  const values = $derived(describeValues(change));
</script>

<div>
  <span class="name">{nameOf(change.path)} <code>{writePath(change.path)}</code></span>
  <span class="values">
    <span class="before">{values.before}</span>
    <ArrowRight size="1rem" aria-hidden="true" />
    <span class="unseen">becomes</span>
    <span>{values.after}</span>
  </span>
</div>

<style>
  div {
    display: grid;
    gap: var(--space-1);
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .name {
    font: var(--type-control);
  }

  code,
  .before {
    color: var(--text-muted);
  }

  .values {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-2);
  }

  .values > :global(svg) {
    align-self: center;
    flex-shrink: 0;
    color: var(--text-muted);
  }
</style>

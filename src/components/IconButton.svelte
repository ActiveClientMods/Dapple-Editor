<!-- A small button that only has an icon. Its text is shown when the pointer rests on it. -->
<script lang="ts">
  import type { Component } from "svelte";

  /** What the button needs. */
  interface Props {
    /** The icon. */
    icon: Component<{ size: string }>;
    /** What it does, for the pointer and for screen readers. */
    label: string;
    /** Whether it can't be used now. */
    isDisabled?: boolean;
    /** Called on a click. */
    onclick: () => void;
  }

  const { icon: Icon, label, isDisabled = false, onclick }: Props = $props();
</script>

<!-- A button that is really disabled would lose the focus, for example after the last undo -->
<button
  type="button"
  aria-label={label}
  title={label}
  aria-disabled={isDisabled}
  onclick={() => {
    if (!isDisabled) onclick();
  }}
>
  <Icon size="1rem" />
</button>

<style>
  button {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: var(--control);
    height: var(--control);
    padding: 0;
    border: 0;
    border-radius: var(--radius);
    background: none;
    color: var(--text-muted);
  }

  button:hover {
    background: var(--hover);
    color: var(--text);
  }

  button[aria-disabled="true"] {
    background: none;
    color: var(--control-rule);
    cursor: default;
  }
</style>

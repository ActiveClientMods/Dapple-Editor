<!-- A button with an optional icon in front of its text. -->
<script lang="ts">
  import type { Component, Snippet } from "svelte";

  /** What the button needs. */
  interface Props {
    /** The most important action of the window is `primary`, and `danger` can't be undone. All others are `plain`. */
    look?: "primary" | "plain" | "danger";
    /** The icon in front of the text. */
    icon?: Component<{ size: string }>;
    /** What it does, for screen readers. It starts with the text. Only needed if others have the same text. */
    label?: string;
    /** Whether it can't be used now. */
    isDisabled?: boolean;
    /** Whether the part that it opens and closes is open. Only needed if there is one. */
    isOpen?: boolean;
    /** Called on a click, with the element of the button. */
    onclick: (button: HTMLElement) => void;
    /** The text. */
    children: Snippet;
  }

  const { look = "plain", icon: Icon, label, isDisabled = false, isOpen, onclick, children }: Props = $props();
</script>

<!-- A button that is really disabled would lose the focus, for example after saving -->
<button
  type="button"
  class={look}
  aria-label={label}
  aria-disabled={isDisabled}
  aria-expanded={isOpen}
  onclick={({ currentTarget }) => {
    if (!isDisabled) onclick(currentTarget);
  }}
>
  {#if Icon}<Icon size="1rem" />{/if}
  {@render children()}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
    justify-content: center;
    gap: var(--space-2);
    min-height: var(--control);
    padding: 0 var(--space-3);
    border: 1px solid var(--control-rule);
    border-radius: var(--radius);
    background: var(--sheet);
    color: var(--text);
    transition: transform var(--fast) var(--ease);
  }

  button:hover {
    background: var(--hover);
  }

  button:active {
    transform: scale(0.98);
  }

  .primary {
    border-color: var(--action);
    background: var(--action);
    color: var(--on-action);
  }

  .primary:hover {
    border-color: var(--action-hover);
    background: var(--action-hover);
  }

  .danger {
    color: var(--danger);
  }

  .danger:hover {
    border-color: var(--danger);
  }

  button[aria-disabled="true"] {
    border-color: var(--rule);
    background: none;
    color: var(--text-muted);
    cursor: default;
    transform: none;
  }
</style>

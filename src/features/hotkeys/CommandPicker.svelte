<!--
  Finds one of the many commands of komorebi. The list below the field shows what fits to the text in it. Without a
  list, every text counts.
-->
<script lang="ts">
  import type { CommandInfo } from "../../backend/generated/CommandInfo";
  import { findCommands } from "../../hotkeys/find-commands";

  /** What it needs. */
  interface Props {
    /** All commands. */
    commands: readonly CommandInfo[];
    /** The name of the chosen one. It is empty if there is none. */
    name: string;
    /** The id of the element with the name of this field. */
    labelledby: string;
    /** Called with the name of another command. */
    onpick: (name: string) => void;
  }

  const { commands, name, labelledby, onpick }: Props = $props();
  const id = $props.id();

  /** What was written since the field got the focus. Without anything, all commands are shown. */
  let written = $state<string>();
  let isOpen = $state(false);
  let position = $state(0);
  const found = $derived(findCommands(commands, written ?? ""));
  let list = $state<HTMLElement>();

  /** Shows the list and starts at the chosen command. */
  function open(): void {
    if (isOpen || commands.length === 0) return;
    isOpen = true;
    position = Math.max(
      0,
      found.findIndex((one) => one.name === name),
    );
  }

  /**
   * Ends the search.
   *
   * @param chosen - The name of the command. Without one, the old one stays.
   */
  function close(chosen?: string): void {
    isOpen = false;
    written = undefined;
    if (chosen !== undefined && chosen !== name) onpick(chosen);
  }

  /** Takes what is written if it is the name of a command. */
  function leave(): void {
    const text = written?.trim() ?? "";
    const isName = commands.length === 0 || commands.some((one) => one.name === text);
    close(text !== "" && isName ? text : undefined);
  }

  /**
   * Moves through the list and chooses from it.
   *
   * @param event - The key.
   */
  function listen(event: KeyboardEvent): void {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step !== undefined && commands.length > 0) {
      event.preventDefault();
      if (!isOpen) open();
      else if (found.length > 0) position = (position + step + found.length) % found.length;
    } else if (event.key === "Enter") {
      if (isOpen) event.preventDefault();
      if (isOpen) close(found[position]?.name);
      else leave();
    } else if (event.key === "Escape" && isOpen) {
      event.preventDefault();
      close();
    }
  }

  $effect(() => {
    if (isOpen) list?.children[position]?.scrollIntoView({ block: "nearest" });
  });
</script>

<span class="field">
  <input
    type="text"
    role="combobox"
    value={written ?? name}
    placeholder="Search a command"
    spellcheck="false"
    autocomplete="off"
    aria-labelledby={labelledby}
    aria-expanded={isOpen}
    aria-controls={`${id}-list`}
    aria-autocomplete="list"
    aria-activedescendant={isOpen && found.length > 0 ? `${id}-${position}` : undefined}
    onclick={open}
    oninput={(event) => {
      written = event.currentTarget.value;
      open();
      position = 0;
    }}
    onkeydown={listen}
    onblur={leave}
  />
  {#if isOpen}
    <ul
      id={`${id}-list`}
      role="listbox"
      aria-labelledby={labelledby}
      popover="manual"
      bind:this={list}
      {@attach (element: HTMLElement) => {
        element.showPopover();
      }}
    >
      {#each found as { name: one, description }, index (one)}
        <!-- The keys are heard in the field, which keeps the focus -->
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          id={`${id}-${index}`}
          role="option"
          aria-selected={index === position}
          onpointerdown={(event) => {
            event.preventDefault();
          }}
          onclick={() => {
            close(one);
          }}
        >
          <span>{one}</span>
          <span class="description">{description}</span>
        </li>
      {:else}
        <li role="option" aria-selected="false" aria-disabled="true" class="none">No command fits to this text.</li>
      {/each}
    </ul>
  {/if}
</span>

<style>
  .field {
    display: grid;
    min-width: 0;
    anchor-scope: --command;
  }

  input {
    width: 100%;
    anchor-name: --command;
  }

  ul {
    position-anchor: --command;
    position-area: bottom span-right;
    position-try-fallbacks: flip-block;
    /* It goes with its field when that is scrolled away */
    position-visibility: anchors-visible;
    inset: auto;
    overflow: auto;
    width: max-content;
    min-width: anchor-size(width);
    max-width: 24rem;
    max-height: 18rem;
    margin: var(--space-1) 0;
    padding: var(--space-1);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    background: var(--raised);
    box-shadow: var(--shadow);
    color: var(--text);
  }

  li {
    display: grid;
    padding: 0.375rem var(--space-2);
    border-radius: var(--radius-inner);
    cursor: pointer;
  }

  li:hover {
    background: var(--hover);
  }

  li[aria-selected="true"] {
    background: var(--selected);
  }

  .description {
    color: var(--text-muted);
    font: var(--type-small);
  }

  .none {
    color: var(--text-muted);
    cursor: default;
  }
</style>

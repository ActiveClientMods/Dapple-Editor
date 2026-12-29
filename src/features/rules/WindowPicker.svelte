<!-- The open windows below each other. One of them gives a rule its text. -->
<script lang="ts">
  import type { OpenWindow } from "../../backend/generated/OpenWindow";
  import Notice from "../../components/Notice.svelte";
  import { getWindows } from "./windows";

  /** What it needs. */
  interface Props {
    /** Called with the window that the user picks. */
    onpick: (window: OpenWindow) => void;
  }

  const { onpick }: Props = $props();
  const open = getWindows();
  // What was open the last time can be long gone
  const looking = open.look();
</script>

{#await looking}
  <p>Looking for open windows.</p>
{:then}
  {#if open.failure}
    <Notice text={open.failure} />
  {:else if open.windows?.length === 0}
    <p>komorebi arranges no window at the moment.</p>
  {:else}
    <ul aria-label="Open windows">
      {#each open.windows as window, index (index)}
        <li>
          <button
            type="button"
            onclick={() => {
              onpick(window);
            }}
          >
            <span class="title">{window.title === "" ? "No title" : window.title}</span>
            <code>{window.exe}</code>
            <code>{window.class}</code>
          </button>
        </li>
      {/each}
    </ul>
    <p>These are the windows that komorebi arranges. For any other one, write the text yourself.</p>
  {/if}
{/await}

<style>
  ul {
    max-height: 18rem;
    overflow: auto;
    border: 1px solid var(--rule);
    border-radius: var(--radius);
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }

  button {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-3);
    width: 100%;
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-inner);
    background: none;
    color: var(--text);
    text-align: start;
  }

  button:hover {
    background: var(--hover);
  }

  /* The ring stays inside, as the list cuts off what is outside */
  button:focus-visible {
    outline-offset: -2px;
  }

  .title {
    flex-basis: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  code {
    color: var(--text-muted);
    font: var(--type-file);
    overflow-wrap: anywhere;
  }

  p {
    color: var(--text-muted);
    font: var(--type-small);
  }
</style>

<!-- The pages of the window. A number says how many changes a page has. -->
<script lang="ts">
  import type { Component } from "svelte";

  /** A page in the navigation. */
  interface Entry {
    /** Its title. */
    title: string;
    /** Its picture. */
    icon: Component<{ size: string }>;
    /** How many of its settings are changed. */
    changes: number;
  }

  /** What the navigation needs. */
  interface Props {
    /** The pages in groups. */
    groups: readonly { title: string; entries: readonly Entry[] }[];
    /** The title of the page that is shown. */
    current: string;
    /** Called with the title of another page. */
    onselect: (title: string) => void;
  }

  const { groups, current, onselect }: Props = $props();
</script>

<nav aria-label="Pages">
  {#each groups as group (group.title)}
    <div class="group">
      <h2>{group.title}</h2>
      <ul>
        {#each group.entries as { title, icon: Icon, changes } (title)}
          <li>
            <button
              type="button"
              aria-current={title === current ? "page" : undefined}
              onclick={(event) => {
                // In a narrow window, it can be half outside
                event.currentTarget.scrollIntoView({ block: "nearest", inline: "nearest" });
                onselect(title);
              }}
            >
              <Icon size="1rem" />
              <span class="title" data-title={title}>{title}</span>
              {#if changes > 0}
                <span class="count" aria-hidden="true">{changes}</span>
                <span class="unseen">{changes === 1 ? "1 change" : `${changes} changes`}</span>
              {/if}
            </button>
          </li>
        {/each}
      </ul>
    </div>
  {/each}
</nav>

<style>
  nav {
    /* Text that is only for screen readers stays inside, so it can't make the window scroll */
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    overflow: auto;
    padding: var(--space-4) var(--space-3);
  }

  /* What isn't about komorebi is at the lower edge */
  .group:last-child {
    margin-block-start: auto;
  }

  h2 {
    padding: 0 var(--space-2) var(--space-1);
    color: var(--text-muted);
    font: var(--type-small);
  }

  button {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: var(--control);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius);
    background: none;
    color: var(--text);
    font: var(--type-body);
    text-align: start;
    white-space: nowrap;
  }

  button:hover {
    background: var(--hover);
  }

  button > :global(svg) {
    flex-shrink: 0;
    color: var(--text-muted);
  }

  .title {
    display: grid;
    flex: 1 1 auto;
  }

  /* The title of the current page is wider. All others have the space for it, so nothing moves */
  .title::after {
    visibility: hidden;
    overflow: hidden;
    height: 0;
    content: attr(data-title) / "";
    font: var(--type-control);
  }

  [aria-current="page"] {
    background: var(--selected);
    font: var(--type-control);
  }

  [aria-current="page"] > :global(svg) {
    color: var(--action);
  }

  .count {
    min-width: 1.25rem;
    padding: 0.125rem 0.375rem;
    border-radius: 1rem;
    background: var(--action);
    color: var(--on-action);
    font: var(--type-small);
    text-align: center;
  }

  /* The same width as in the layout of the window, see App.svelte */
  @media (width < 48rem) {
    nav {
      flex-direction: row;
      gap: var(--space-1);
      padding: var(--space-2) var(--space-3);
    }

    /* The next page is always cut off, which shows that there is more */
    nav::-webkit-scrollbar {
      display: none;
    }

    button {
      gap: var(--space-2);
    }

    h2 {
      display: none;
    }

    /* Only a dot on the icon, as a number would push the other pages aside */
    .count {
      position: absolute;
      top: 0.25rem;
      left: 1.125rem;
      width: 0.5rem;
      min-width: 0;
      height: 0.5rem;
      padding: 0;
      font-size: 0;
    }

    ul {
      display: flex;
      gap: var(--space-1);
    }
  }
</style>

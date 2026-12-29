<!-- The pages of the window. A number says how many changes a page has. -->
<script lang="ts">
  /** A page in the navigation. */
  interface Entry {
    /** Its title. */
    title: string;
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
        {#each group.entries as { title, changes } (title)}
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
              {title}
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
    display: grid;
    align-content: start;
    gap: var(--space-4);
    overflow: auto;
    padding: var(--space-6) var(--space-3);
    border-inline-end: 1px solid var(--rule);
    background: var(--side);
  }

  h2 {
    padding: 0 var(--space-3) var(--space-1);
    color: var(--text-muted);
    font: var(--type-small);
  }

  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    width: 100%;
    padding: var(--space-2) var(--space-3);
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

  [aria-current="page"] {
    background: var(--selected);
    font: var(--type-control);
  }

  .count {
    color: var(--action);
    font: var(--type-control);
  }

  /* The same width as in the layout of the window, see App.svelte */
  @media (width < 48rem) {
    nav {
      display: flex;
      gap: var(--space-1);
      padding: var(--space-2) var(--space-3);
      border-inline-end: 0;
      border-block-end: 1px solid var(--rule);
    }

    h2 {
      display: none;
    }

    ul {
      display: flex;
      gap: var(--space-1);
    }
  }
</style>

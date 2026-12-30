<!-- The settings that were found. Each leads to its place on a page. -->
<script lang="ts">
  import PageHeading from "../../components/PageHeading.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import { writePath } from "../../settings/describe-change";
  import type { FoundSetting } from "../../settings/search";
  import { toWords } from "../../settings/words";
  import type { Place } from "../../state/place.svelte";
  import Explanation from "../settings/Explanation.svelte";
  import FileName from "../settings/FileName.svelte";

  /** What it needs. */
  interface Props {
    /** The settings, the best ones first. */
    results: readonly FoundSetting[];
    /** The page that is shown. */
    place: Place;
  }

  const { results, place }: Props = $props();
  const summary = $derived(results.length === 1 ? "1 setting fits." : `${results.length} settings fit.`);

  /**
   * Moves between the results with the arrow keys.
   *
   * @param event - The key.
   */
  function move(event: KeyboardEvent): void {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step === undefined || !(event.currentTarget instanceof HTMLElement)) return;
    event.preventDefault();
    const row = event.currentTarget.closest("li");
    const next = step > 0 ? row?.nextElementSibling : row?.previousElementSibling;
    next?.querySelector("button")?.focus();
  }
</script>

<section>
  <PageHeading title="Search" summary={results.length === 0 ? "No setting fits. Try fewer or other words." : summary} />
  <span class="unseen" role="status">{results.length === 0 ? "No setting fits." : summary}</span>
  {#if results.length > 0}<Sheet>
      <ul aria-label="Results">
        {#each results as { path, name, around, description }, index (index)}
          <li>
            <span class="around">{around.join(" / ")}</span>
            <button
              type="button"
              title={writePath(path)}
              onkeydown={move}
              onclick={() => {
                place.show(path);
              }}
            >
              {toWords(name)}
              <FileName {name} />
            </button>
            {#if description}<div class="about"><Explanation text={description} /></div>{/if}
          </li>
        {/each}
      </ul>
    </Sheet>{/if}
</section>

<style>
  section {
    display: grid;
    align-content: start;
    gap: var(--space-6);
    max-width: var(--page);
    margin-inline: auto;
  }

  li {
    position: relative;
    display: grid;
    justify-items: start;
    gap: var(--space-1);
    padding: var(--space-3) var(--space-4);
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }

  li:hover {
    background: var(--hover);
  }

  .around {
    color: var(--text-muted);
    font: var(--type-small);
  }

  button {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-2);
    padding: 0;
    border: 0;
    border-radius: var(--radius-inner);
    background: none;
    color: var(--text);
    text-align: start;
  }

  /* The whole line can be clicked */
  button::after {
    position: absolute;
    inset: 0;
    content: "";
  }

  /* The page has the whole explanation */
  .about {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
</style>

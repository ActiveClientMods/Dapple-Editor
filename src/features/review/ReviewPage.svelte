<!-- Everything that saving would do: problems, each change with both values, and the exact lines. -->
<script lang="ts">
  import type { Review } from "../../backend/generated/Review";
  import LineComparison from "../../components/LineComparison.svelte";
  import Notice from "../../components/Notice.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import type { Editor } from "../../state/editor.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Place } from "../../state/place.svelte";
  import type { AboutFile } from "../../state/about-file.svelte";
  import Changes from "./Changes.svelte";
  import Problems from "./Problems.svelte";

  /** What the page needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** Knows what saving would do. */
    preview: AboutFile<Review>;
    /** The page that is shown. */
    place: Place;
  }

  const { editor, openFile, preview, place }: Props = $props();
  const review = $derived(preview.answer);
  const changes = $derived(openFile.changes);

  $effect(() => {
    void preview.load();
  });
</script>

<section>
  <PageHeading title="Review" summary="What saving would change in your file. All other lines stay as they are." />
  {#if preview.failure}<Notice text={preview.failure} />{/if}
  {#if review}<Problems problems={review.problems} {place} />{/if}
  {#if changes.length === 0}
    <p>No change waits to be saved.</p>
  {:else}
    <Changes {editor} {changes} keptUntilRestart={review?.keptUntilRestart ?? []} {place} />
    {#if review && review.lines.length > 0}
      <div>
        <h2>Lines in the file</h2>
        <Sheet><LineComparison parts={review.lines} /></Sheet>
      </div>
    {/if}
  {/if}
</section>

<style>
  section {
    display: grid;
    align-content: start;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-6);
    max-width: var(--page);
    margin-inline: auto;
  }

  h2 {
    margin-block-end: var(--space-2);
    font: var(--type-heading);
  }

  p {
    color: var(--text-muted);
  }
</style>

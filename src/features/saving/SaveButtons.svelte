<!-- Leads to the review and saves, also with Ctrl+S. -->
<script lang="ts">
  import Save from "@lucide/svelte/icons/save";
  import Button from "../../components/Button.svelte";
  import Steady from "../../components/Steady.svelte";
  import { REVIEW } from "../../settings/pages";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Place } from "../../state/place.svelte";
  import type { Saving } from "../../state/saving.svelte";

  /** What the buttons need. */
  interface Props {
    /** The state of the settings file. */
    openFile: OpenFile;
    /** Saves the file. */
    saving: Saving;
    /** The page that is shown. */
    place: Place;
  }

  const { openFile, saving, place }: Props = $props();
  const count = $derived(openFile.changes.length);
  const review = $derived(count === 0 ? "Review" : `Review ${count} ${count === 1 ? "change" : "changes"}`);
  // A click right after writing into a field comes before the change is made
  const isDisabled = $derived(count === 0 && !openFile.steps.isBusy);

  /** Saves the file, and shows the review if something is wrong with a change. */
  async function save(): Promise<void> {
    if ((await saving.save()) === "hasProblems") place.open(REVIEW);
  }

  /**
   * Listens for Ctrl+S.
   *
   * @param event - The key.
   */
  function listen(event: KeyboardEvent): void {
    if (!event.ctrlKey || event.altKey || event.shiftKey || event.key.toLowerCase() !== "s") return;
    event.preventDefault();
    const field = document.activeElement;
    if (field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement) {
      // A field hands its text over when it is left
      field.blur();
      field.focus();
    }
    void save();
  }
</script>

<svelte:window onkeydown={listen} />

<div>
  <Button
    {isDisabled}
    onclick={() => {
      place.open(REVIEW);
    }}
  >
    <Steady text={review} longest="Review 88 changes" />
  </Button>
  <Button look="primary" icon={Save} {isDisabled} onclick={() => void save()}>Save</Button>
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>

<!-- One earlier version: when it was replaced, how it differs, and buttons that restore and delete it. -->
<script lang="ts">
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import type { FileBackend } from "../../backend/file-backend";
  import { describeFailure } from "../../backend/describe-failure";
  import type { EarlierVersion } from "../../backend/generated/EarlierVersion";
  import Button from "../../components/Button.svelte";
  import Fold from "../../components/Fold.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import LineComparison from "../../components/LineComparison.svelte";
  import Notice from "../../components/Notice.svelte";
  import type { Splitter } from "../../settings/json-tokens";
  import type { Saving } from "../../state/saving.svelte";

  /** What the row needs. */
  interface Props {
    /** Compares versions. */
    backend: Pick<FileBackend<unknown, never, unknown>, "compareWithBackup">;
    /** Restores the version. */
    saving: Pick<Saving, "restore">;
    /** The version. */
    version: EarlierVersion;
    /** Deletes the version. */
    ondelete: () => void;
    /** Splits a text into pieces that differ in colour. Without it, it is a settings file. */
    split?: Splitter;
  }

  const { backend, saving, version, ondelete, split }: Props = $props();
  const time = $derived(
    new Intl.DateTimeFormat("en-GB", { dateStyle: "medium", timeStyle: "medium" }).format(version.id),
  );
</script>

<div class="row">
  <div class="about">
    <Fold>
      {#snippet title()}
        <span class="title">
          <span class="time">Until {time}</span>
          {#if version.isFirst}<span class="first">First backup</span>{/if}
        </span>
      {/snippet}
      {#await backend.compareWithBackup(version.id) then parts}
        {#if parts.length === 0}
          <p>Your file has the same content.</p>
        {:else}
          <p>What restoring it changes in your file:</p>
          <LineComparison {parts} {...split && { split }} />
        {/if}
      {:catch failure}
        <Notice text={describeFailure(failure)} />
      {/await}
    </Fold>
  </div>
  <div class="actions">
    <Button label={`Restore: until ${time}`} onclick={() => void saving.restore(version.id)}>Restore</Button>
    <IconButton icon={Trash2} label={`Delete: until ${time}`} onclick={ondelete} />
  </div>
</div>

<style>
  .row {
    position: relative;
  }

  .about {
    display: grid;
    justify-items: start;
    grid-template-columns: minmax(0, 1fr);
  }

  .about > :global(button) {
    max-width: calc(100% - 8.5rem);
    /* As high as the buttons next to it, so that it stays where it is when the comparison opens */
    min-height: var(--control);
  }

  .about > :global(div) {
    justify-self: stretch;
    margin-block-start: var(--space-3);
  }

  /* The buttons stay on the line with the time, also when the comparison is open */
  .actions {
    display: flex;
    gap: var(--space-1);
    position: absolute;
    inset-block-start: 0;
    inset-inline-end: 0;
  }

  .title {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-3);
  }

  .time {
    font: var(--type-control);
  }

  .first,
  p {
    color: var(--text-muted);
  }

  p {
    margin-block-end: var(--space-2);
  }
</style>

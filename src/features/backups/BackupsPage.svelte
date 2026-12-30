<!-- The page with the earlier versions of the file. -->
<script lang="ts">
  import type { Backend } from "../../backend/backend";
  import PageHeading from "../../components/PageHeading.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Saving } from "../../state/saving.svelte";
  import Backups from "./Backups.svelte";

  /** What the page needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Backend;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** Restores a version. */
    saving: Saving;
  }

  const { backend, openFile, saving }: Props = $props();
</script>

<section>
  <PageHeading
    title="Backups"
    summary="Dapple keeps your file as it was before each save: the very first version for good, and the last ten."
  />
  <Backups {backend} {openFile} {saving} />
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
</style>

<!-- The page with the earlier versions of the file. -->
<script lang="ts">
  import type { Backend } from "../../backend/backend";
  import Button from "../../components/Button.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Place } from "../../state/place.svelte";
  import type { Saving } from "../../state/saving.svelte";
  import { PREFERENCES } from "../../settings/pages";
  import { getPreferences } from "../preferences/preferences";
  import Backups from "./Backups.svelte";

  /** What the page needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Backend;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** Restores a version. */
    saving: Saving;
    /** The page that is shown. */
    place: Place;
  }

  const { backend, openFile, saving, place }: Props = $props();
  const preferences = getPreferences();
  const kept = $derived(preferences.chosen.keptBackups);
</script>

<section>
  <PageHeading
    title="Backups"
    summary={`Dapple keeps your file as it was before each save: the first backup, and the last ${kept === 1 ? "one" : kept}.`}
  />
  <Backups {backend} {openFile} {saving}>
    <Button
      onclick={() => {
        place.open(PREFERENCES);
      }}
    >
      Choose how many to keep
    </Button>
  </Backups>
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

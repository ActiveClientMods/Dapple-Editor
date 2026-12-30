<!-- The page with the profiles: settings files that are kept under a name. -->
<script lang="ts">
  import FolderOpen from "@lucide/svelte/icons/folder-open";
  import { tick, untrack } from "svelte";
  import type { Backend } from "../../backend/backend";
  import Button from "../../components/Button.svelte";
  import { keepFocus } from "../../components/keep-focus";
  import Notice from "../../components/Notice.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import { ProfileList } from "../../state/profile-list.svelte";
  import type { Saving } from "../../state/saving.svelte";
  import NameField from "./NameField.svelte";
  import ProfileRow from "./ProfileRow.svelte";

  /** What the page needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Pick<Backend, "profiles">;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** Shows the file after a profile was used. */
    saving: Saving;
  }

  const { backend, openFile, saving }: Props = $props();
  const id = $props.id();
  const list = untrack(() => new ProfileList(backend.profiles, openFile, saving));
  const isWaiting = $derived(openFile.changes.length > 0);
  let rows = $state<HTMLElement>();

  $effect(() => {
    void list.load();
  });

  /**
   * Gives the focus to the button that renames a profile. Its row can be a new one.
   *
   * @param name - The name of the profile.
   */
  async function focusRow(name: string): Promise<void> {
    await tick();
    rows?.querySelector<HTMLElement>(`[data-name="${CSS.escape(name)}"] [data-renames] button`)?.focus();
  }
</script>

<section {@attach keepFocus}>
  <PageHeading
    title="Profiles"
    summary="Keep all your settings under a name, and switch between them. Your hotkeys stay the same."
  />
  <div class="new">
    <h2 {id}>Name of a new profile</h2>
    <NameField labelledby={id} action="Add profile" onname={(name: string) => list.add(name)} />
    <p>
      {isWaiting
        ? "Your last changes aren't saved yet, so the profile won't have them. Save first to include them."
        : "It gets a copy of your settings file. Later changes don't change the profile until you update it."}
    </p>
  </div>
  {#if list.failure}<Notice text={list.failure} />{/if}
  {#if list.profiles?.length}
    <Sheet>
      <ul bind:this={rows}>
        <!-- What was compared is old when the file changes -->
        {#each list.profiles as profile (`${profile.name} ${openFile.readings}`)}
          <li data-name={profile.name}>
            <ProfileRow backend={backend.profiles} {list} {profile} onnamed={(name: string) => void focusRow(name)} />
          </li>
        {/each}
      </ul>
    </Sheet>
  {/if}
  <div>
    <Button icon={FolderOpen} onclick={() => void list.openFolder()}>Open the folder</Button>
    <p>Each profile is a usual settings file there. Copy one to give it away, or put one there to use it here.</p>
  </div>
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

  .new {
    display: grid;
    gap: var(--space-2);
    max-width: var(--line-length);
  }

  h2 {
    font: var(--type-control);
  }

  p {
    max-width: var(--line-length);
    color: var(--text-muted);
  }

  div > p {
    margin-block-start: var(--space-2);
  }

  .new > p {
    margin-block-start: 0;
  }

  li {
    padding: var(--space-2) var(--space-4);
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }
</style>

<!-- One profile: its name, how it differs from the settings file, and what can be done with it. -->
<script lang="ts">
  import Pencil from "@lucide/svelte/icons/pencil";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import { describeFailure } from "../../backend/describe-failure";
  import type { ProfileUsage } from "../../backend/generated/ProfileUsage";
  import type { ProfileView } from "../../backend/generated/ProfileView";
  import type { ProfileBackend } from "../../backend/profile-backend";
  import Button from "../../components/Button.svelte";
  import Fold from "../../components/Fold.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import LineComparison from "../../components/LineComparison.svelte";
  import Notice from "../../components/Notice.svelte";
  import type { ProfileList } from "../../state/profile-list.svelte";
  import NameField from "./NameField.svelte";

  /** What the row needs. */
  interface Props {
    /** Compares profiles. */
    backend: Pick<ProfileBackend, "compare">;
    /** Changes the profiles. */
    list: ProfileList;
    /** The profile. */
    profile: ProfileView;
    /** Called when the field for the name is gone, with the name of the profile from now on. */
    onnamed: (name: string) => void;
  }

  /** What the row says about the open file. */
  const USAGES: Readonly<Record<ProfileUsage, string>> = {
    other: "",
    inUse: "In use",
    changed: "In use, your file has changed since",
  };

  const { backend, list, profile, onnamed }: Props = $props();
  const id = $props.id();
  const name = $derived(profile.name);
  let isRenaming = $state(false);

  /**
   * Puts the field for the name away.
   *
   * @param now - The name of the profile from now on.
   */
  function stopRenaming(now: string): void {
    isRenaming = false;
    onnamed(now);
  }
</script>

<div class="row">
  <div class="about">
    {#if isRenaming}
      <!-- svelte-ignore a11y_no_static_element_interactions (Escape is only a shorter way to the button "Cancel") -->
      <div
        class="renaming"
        onkeydown={(event) => {
          if (event.key === "Escape") stopRenaming(name);
        }}
      >
        <span {id} class="unseen">New name of {name}</span>
        <NameField
          labelledby={id}
          start={name}
          action="Rename"
          attachment={(field: HTMLInputElement) => {
            field.select();
          }}
          onname={async (newName: string) => {
            const problem = newName === name ? undefined : await list.rename(name, newName);
            if (problem === undefined) stopRenaming(newName);
            return problem;
          }}
        >
          <Button
            onclick={() => {
              stopRenaming(name);
            }}
          >
            Cancel
          </Button>
        </NameField>
      </div>
    {:else}
      <Fold>
        {#snippet title()}
          <span class="title">
            <span class="name">{name}</span>
            {#if USAGES[profile.usage]}<span class="usage">{USAGES[profile.usage]}</span>{/if}
          </span>
        {/snippet}
        {#await backend.compare(name) then parts}
          {#if parts.length === 0}
            <p>Your file has the same content.</p>
          {:else}
            <p>What using it changes in your file:</p>
            <LineComparison {parts} />
          {/if}
        {:catch failure}
          <Notice text={describeFailure(failure)} />
        {/await}
      </Fold>
    {/if}
  </div>
  <!-- They stay while the name is written, only out of sight, so the row keeps its height -->
  <div class={["actions", { hidden: isRenaming }]}>
    <Button label={`Use: ${name}`} isDisabled={profile.usage === "inUse"} onclick={() => void list.use(name)}>
      Use
    </Button>
    <Button label={`Update: ${name}`} isDisabled={profile.usage === "inUse"} onclick={() => void list.update(name)}>
      Update
    </Button>
    <!-- The page looks for this one to give it the focus back -->
    <span data-renames>
      <IconButton
        icon={Pencil}
        label={`Rename: ${name}`}
        onclick={() => {
          isRenaming = true;
        }}
      />
    </span>
    <IconButton icon={Trash2} label={`Delete: ${name}`} onclick={() => void list.delete(name)} />
  </div>
</div>

<style>
  .row {
    /* The place of the buttons */
    --actions: 14.25rem;

    position: relative;
  }

  .about {
    display: grid;
    justify-items: start;
    grid-template-columns: minmax(0, 1fr);
  }

  .about > :global(button) {
    max-width: calc(100% - var(--actions));
    /* As high as the buttons next to it, so that it stays where it is when the comparison opens */
    min-height: var(--control);
  }

  .about > :global(div) {
    justify-self: stretch;
    margin-block-start: var(--space-3);
  }

  .about > .renaming {
    margin-block-start: 0;
  }

  /* The buttons stay on the line with the name, also when the comparison is open */
  .actions {
    display: flex;
    gap: var(--space-1);
    position: absolute;
    inset-block-start: 0;
    inset-inline-end: 0;
  }

  .hidden {
    visibility: hidden;
  }

  .title {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-3);
    min-width: 0;
  }

  .name {
    min-width: 0;
    font: var(--type-control);
    overflow-wrap: anywhere;
  }

  .usage,
  p {
    color: var(--text-muted);
  }

  p {
    margin-block-end: var(--space-2);
  }
</style>

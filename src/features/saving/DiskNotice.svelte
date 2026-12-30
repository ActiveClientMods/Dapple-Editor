<!-- What the user has to know or decide because another program changed the file on the disk. -->
<script lang="ts" generics="Lost">
  import type { Snippet } from "svelte";
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import type { Saving } from "../../state/saving.svelte";

  /** What it needs. */
  interface Props {
    /** Knows what happened on the disk. */
    saving: Pick<Saving, "failure" | "conflict" | "reapply" | "drop" | "keepEditing" | "look" | "forgetLost"> & {
      readonly lost: readonly Lost[];
    };
    /** What the file is called in a sentence. */
    name: string;
    /** The title of the page where another file can be chosen. */
    page: string;
    /** Shows a change that didn't fit any more. */
    change: Snippet<[Lost]>;
  }

  const { saving, name, page, change }: Props = $props();
  const isEmpty = $derived(!saving.conflict && !saving.failure && saving.lost.length === 0);
</script>

<!-- It is always there, as screen readers only read what appears in something they already know -->
<div role="status" aria-label={`Changes of the ${name} on the disk`} class={{ filled: !isEmpty }}>
  {#if saving.failure}<Notice text={saving.failure} />{/if}
  {#if saving.conflict === "changed"}
    <Notice
      kind="warning"
      text={`Another program changed the ${name}. Your changes are still here, but they are not saved.`}
    />
    <div class="actions">
      <Button onclick={() => void saving.reapply()}>Load it and apply my changes again</Button>
      <Button onclick={() => void saving.drop()}>Load it and drop my changes</Button>
      <Button
        onclick={() => {
          saving.keepEditing();
        }}
      >
        Keep editing
      </Button>
    </div>
  {:else if saving.conflict === "missing"}
    <Notice
      kind="warning"
      text={`The ${name} isn't there any more. Put it back, or choose another one on the page “${page}”.`}
    />
    <div class="actions">
      <Button onclick={() => void saving.look()}>Look again</Button>
      <Button
        onclick={() => {
          saving.keepEditing();
        }}
      >
        Keep editing
      </Button>
    </div>
  {/if}
  {#if saving.lost.length > 0}
    <Notice
      kind="warning"
      text="These changes were not made again, as the same places are different in the new content."
    />
    <ul>
      {#each saving.lost as lost, index (index)}
        <li>{@render change(lost)}</li>
      {/each}
    </ul>
    <div class="actions">
      <Button
        onclick={() => {
          saving.forgetLost();
        }}
      >
        Close
      </Button>
    </div>
  {/if}
</div>

<style>
  .filled {
    display: grid;
    gap: var(--space-3);
    overflow: auto;
    max-height: 50vh;
    padding: var(--space-4);
    border-block-start: 1px solid var(--rule);
    background: var(--side);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  ul {
    display: grid;
    gap: var(--space-2);
  }
</style>

<!-- A list of values. Values can be added at its end, changed and removed. -->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import type { Kind } from "../../backend/generated/Kind";
  import Button from "../../components/Button.svelte";
  import Fold from "../../components/Fold.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import { startingValue } from "../../settings/kinds";
  import type { SettingsPath } from "../../settings/values";
  import { mention } from "../../settings/words";
  import type { Editor } from "../../state/editor.svelte";
  import Field from "./Field.svelte";
  import { getTarget, isAround, rowId } from "./target";

  /** What the field needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the list. */
    path: SettingsPath;
    /** What the list can hold. */
    kind: Extract<Kind, { kind: "list" }>;
    /** The id of the element with its name. */
    labelledby: string;
  }

  /** Kinds that fit on one line. */
  const SHORT = ["switch", "number", "text", "path", "colour", "choice"];

  const { editor, path, kind, labelledby }: Props = $props();
  const id = $props.id();
  const target = getTarget();
  const value = $derived(editor.valueAt(path));
  const values = $derived(Array.isArray(value) ? value : []);
  const isShort = $derived(SHORT.includes(kind.item.kind));
</script>

<div class="list" role="group" aria-labelledby={labelledby}>
  {#each values as value, index (index)}
    <div class="item" id={rowId([...path, index])}>
      <span class="unseen" id={`${id}-${index}`}>{`Number ${index + 1}`}</span>
      <div class="field">
        {#if isShort}
          <Field {editor} path={[...path, index]} kind={kind.item} labelledby={`${labelledby} ${id}-${index}`} />
        {:else}
          <Fold isOpen={isAround([...path, index], target)}>
            {#snippet title()}<span class="title">{index + 1}. {mention(value)}</span>{/snippet}
            <Field {editor} path={[...path, index]} kind={kind.item} labelledby={`${labelledby} ${id}-${index}`} />
          </Fold>
        {/if}
      </div>
      {#if values.length > (kind.fewest ?? 0)}
        <IconButton
          icon={X}
          label={`Remove number ${index + 1}`}
          onclick={() => {
            editor.remove([...path, index]);
          }}
        />
      {/if}
    </div>
  {:else}
    <p>Nothing in it yet.</p>
  {/each}
  {#if values.length < (kind.most ?? Infinity)}
    <div>
      <Button
        icon={Plus}
        onclick={() => {
          editor.add(path, startingValue(kind.item));
        }}
      >
        Add
      </Button>
    </div>
  {/if}
</div>

<style>
  .list {
    display: grid;
    gap: var(--space-2);
    padding-block: var(--space-2);
  }

  .item {
    display: flex;
    align-items: start;
    gap: var(--space-2);
  }

  .field {
    display: grid;
    flex: 1 1 auto;
    justify-items: start;
    max-width: 100%;
    min-width: 0;
  }

  .field > :global(div) {
    justify-self: stretch;
  }

  .title {
    overflow-wrap: anywhere;
  }

  p {
    color: var(--text-muted);
  }
</style>

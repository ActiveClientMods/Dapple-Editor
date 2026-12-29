<!-- Values that each have a name of their own, for example a number of windows. -->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import type { Kind } from "../../backend/generated/Kind";
  import IconButton from "../../components/IconButton.svelte";
  import TextField from "../../components/TextField.svelte";
  import { startingValue } from "../../settings/kinds";
  import { isObject, type SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import Field from "./Field.svelte";
  import { rowId } from "./target";

  /** What the field needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the map. */
    path: SettingsPath;
    /** What the map can hold. */
    kind: Extract<Kind, { kind: "map" }>;
    /** The id of the element with its name. */
    labelledby: string;
  }

  const { editor, path, kind, labelledby }: Props = $props();
  const id = $props.id();
  const value = $derived(editor.valueAt(path));
  const names = $derived(isObject(value) ? Object.keys(value) : []);

  /**
   * Says why a name can't be added.
   *
   * @param name - The name.
   * @returns The reason, or nothing if it can.
   */
  function check(name: string): string | undefined {
    if (names.includes(name)) return "This name is already there.";
    if (kind.hasNumbersAsNames && !/^\d+$/.test(name)) return "Write a whole number.";
    return name === "" ? "Write a name." : undefined;
  }
</script>

<div class="map" role="group" aria-labelledby={labelledby}>
  {#each names as name (name)}
    <div class="item" id={rowId([...path, name])}>
      <code id={`${id}-${name}`}>{name}</code>
      <div class="field">
        <Field {editor} path={[...path, name]} kind={kind.item} labelledby={`${labelledby} ${id}-${name}`} />
      </div>
      <IconButton
        icon={X}
        label={`Remove ${name}`}
        onclick={() => {
          editor.remove([...path, name]);
        }}
      />
    </div>
  {:else}
    <p>Nothing in it yet.</p>
  {/each}
  <div class="new">
    <span id={`${id}-new`}>{kind.hasNumbersAsNames ? "Add a number" : "Add a name"}</span>
    {#key names.length}
      <TextField
        value={undefined}
        isFile
        labelledby={`${labelledby} ${id}-new`}
        {check}
        onchange={(name) => {
          editor.set([...path, name], startingValue(kind.item));
        }}
      />
    {/key}
  </div>
</div>

<style>
  .map {
    display: grid;
    gap: var(--space-2);
    padding-block: var(--space-2);
  }

  .item {
    display: flex;
    align-items: start;
    gap: var(--space-3);
  }

  .item code {
    min-width: 1.5rem;
    padding-block: var(--space-2);
  }

  .field {
    flex: 1 1 auto;
    min-width: 0;
  }

  .new {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2);
    color: var(--text-muted);
  }

  p {
    color: var(--text-muted);
  }
</style>

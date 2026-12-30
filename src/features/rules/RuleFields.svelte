<!-- The conditions of a rule. All of them have to be true for a window. -->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import IconButton from "../../components/IconButton.svelte";
  import { type Condition, type ConditionChoices, writeCondition } from "../../settings/rules";
  import type { SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import { rowId } from "../settings/target";
  import AddCondition from "./AddCondition.svelte";
  import ConditionFields from "./ConditionFields.svelte";

  /** What it needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the rule. */
    path: SettingsPath;
    /** What komorebi allows. */
    choices: ConditionChoices;
    /** The conditions of the rule. */
    conditions: readonly Condition[];
  }

  /** The names of the parts of a condition in the file. */
  const NAMES: Readonly<Record<keyof Condition, string>> = {
    kind: "kind",
    comparison: "matching_strategy",
    text: "id",
  };

  const { editor, path, choices, conditions }: Props = $props();
  const value = $derived(editor.valueAt(path));
  const isList = $derived(Array.isArray(value));

  /**
   * Changes a condition. Only the part that differs is written.
   *
   * @param index - Its position.
   * @param part - The new part.
   */
  function change(index: number, part: Partial<Condition>): void {
    const conditionPath = isList ? [...path, index] : path;
    for (const [name, text] of Object.entries(part)) {
      editor.set([...conditionPath, NAMES[name as keyof Condition]], text);
    }
  }

  /**
   * Adds a condition. A rule without a list gets one for this.
   *
   * @param condition - The condition.
   */
  function add(condition: Condition): void {
    if (isList) editor.add(path, writeCondition(condition));
    else if (value !== undefined) editor.set(path, [value, writeCondition(condition)]);
  }
</script>

<ul>
  {#each conditions as condition, index (index)}
    <li id={rowId([...path, index])}>
      <ConditionFields
        {choices}
        {condition}
        onchange={(part: Partial<Condition>) => {
          change(index, part);
        }}
      />
      <div class="end">
        {#if conditions.length > 1}<IconButton
            icon={X}
            label={`Remove condition ${index + 1}`}
            onclick={() => {
              editor.remove([...path, index]);
            }}
          />{/if}
      </div>
    </li>
  {/each}
</ul>
<AddCondition text="Add condition" {choices} onadd={add} />

<style>
  ul {
    display: grid;
    gap: var(--space-2);
    padding-block: var(--space-2);
  }

  /* The place stays, so that the fields keep their width */
  .end {
    flex-shrink: 0;
    width: var(--control);
  }

  li {
    display: flex;
    align-items: start;
    gap: var(--space-2);
  }
</style>

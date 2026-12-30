<!-- A list of rules, each written as a sentence. A rule opens to change it. -->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import type { Kind } from "../../backend/generated/Kind";
  import Fold from "../../components/Fold.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import { type Condition, type ConditionChoices, readRule, writeCondition } from "../../settings/rules";
  import type { SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import Field from "../settings/Field.svelte";
  import { getTarget, isAround, rowId } from "../settings/target";
  import AddCondition from "./AddCondition.svelte";
  import RuleFields from "./RuleFields.svelte";
  import RuleText from "./RuleText.svelte";

  /** What the list needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the list. */
    path: SettingsPath;
    /** The kind of a rule, for one that has another form. */
    item: Kind;
    /** What komorebi allows in a condition. */
    choices: ConditionChoices;
    /** The id of the element with the name of the list. */
    labelledby: string;
  }

  const { editor, path, item, choices, labelledby }: Props = $props();
  const target = getTarget();
  const value = $derived(editor.valueAt(path));
  const rules = $derived((Array.isArray(value) ? value : []).map((rule) => ({ rule, conditions: readRule(rule) })));
</script>

<div role="group" aria-labelledby={labelledby}>
  {#if rules.length === 0}<p>No rules yet.</p>{/if}
  <ul>
    {#each rules as { rule, conditions }, index (index)}
      <li id={rowId([...path, index])}>
        <div class="rule">
          <Fold isOpen={isAround([...path, index], target)}>
            {#snippet title()}<RuleText {rule} {conditions} />{/snippet}
            {#if conditions}
              <RuleFields {editor} path={[...path, index]} {choices} {conditions} />
            {:else}
              <Field {editor} path={[...path, index]} kind={item} {labelledby} />
            {/if}
          </Fold>
        </div>
        <IconButton
          icon={X}
          label={`Remove rule ${index + 1}`}
          onclick={() => {
            editor.remove([...path, index]);
          }}
        />
      </li>
    {/each}
  </ul>
  <AddCondition
    text="Add rule"
    {choices}
    onadd={(condition: Condition) => {
      editor.add(path, writeCondition(condition));
    }}
  />
</div>

<style>
  div[role="group"] {
    display: grid;
    gap: var(--space-3);
  }

  li {
    display: flex;
    align-items: start;
    padding-block: var(--space-1);
    gap: var(--space-2);
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }

  .rule {
    display: grid;
    flex: 1 1 auto;
    justify-items: start;
    align-content: center;
    min-width: 0;
    min-height: var(--control);
  }

  .rule > :global(div) {
    justify-self: stretch;
    margin-block-end: var(--space-2);
  }

  p {
    color: var(--text-muted);
  }
</style>

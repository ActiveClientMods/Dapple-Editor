<!-- A rule as a sentence, such as "Program is player.exe and title contains Settings". -->
<script lang="ts">
  import type { JsonValue } from "../../backend/generated/serde_json/JsonValue";
  import { type Condition, nameComparison, nameKind } from "../../settings/rules";
  import { mention } from "../../settings/words";

  /** What it shows. */
  interface Props {
    /** The rule as it is in the file. */
    rule: JsonValue;
    /** Its conditions, if it has the usual form. */
    conditions: readonly Condition[] | undefined;
  }

  const { rule, conditions }: Props = $props();
</script>

<span>
  {#if conditions && conditions.length > 0}
    {#each conditions as { kind, comparison, text }, index (index)}
      {index === 0 ? nameKind(kind) : ` and ${nameKind(kind).toLowerCase()}`}
      {nameComparison(comparison)}
      <code>{text}</code>
    {/each}
  {:else}
    {mention(rule)}
  {/if}
</span>

<style>
  span {
    font: var(--type-body);
    overflow-wrap: anywhere;
  }

  code {
    font: var(--type-file);
  }
</style>

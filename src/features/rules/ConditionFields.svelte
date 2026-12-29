<!-- The three fields of a condition: what is compared, how, and with which text. -->
<script lang="ts">
  import Select from "../../components/Select.svelte";
  import TextField from "../../components/TextField.svelte";
  import { type Condition, type ConditionChoices, nameComparison, nameKind } from "../../settings/rules";

  /** What the fields need. */
  interface Props {
    /** What komorebi allows. */
    choices: ConditionChoices;
    /** The condition. */
    condition: Condition;
    /** Called while the text is written. */
    oninput?: (text: string) => void;
    /** Called with the part that changes. */
    onchange: (part: Partial<Condition>) => void;
  }

  const { choices, condition, oninput, onchange }: Props = $props();
  const id = $props.id();
</script>

<div>
  <span class="unseen" id={`${id}-kind`}>What is compared</span>
  <Select
    options={choices.kinds.map((kind) => ({ text: nameKind(kind) }))}
    chosen={choices.kinds.indexOf(condition.kind)}
    otherwise={condition.kind}
    labelledby={`${id}-kind`}
    onchange={(position: number) => {
      onchange({ kind: choices.kinds[position] ?? condition.kind });
    }}
  />
  <span class="unseen" id={`${id}-comparison`}>How it is compared</span>
  <Select
    options={choices.comparisons.map((comparison) => ({ text: nameComparison(comparison) }))}
    chosen={choices.comparisons.indexOf(condition.comparison)}
    otherwise={condition.comparison}
    labelledby={`${id}-comparison`}
    onchange={(position: number) => {
      onchange({ comparison: choices.comparisons[position] ?? condition.comparison });
    }}
  />
  <span class="unseen" id={`${id}-text`}>Text</span>
  <span class="text">
    <TextField
      value={condition.text}
      isFile
      labelledby={`${id}-text`}
      check={(text: string) => (text === "" ? "Write a text to compare with." : undefined)}
      {...oninput && { oninput }}
      onchange={(text: string) => {
        onchange({ text });
      }}
    />
  </span>
</div>

<style>
  div {
    display: flex;
    flex: 1 1 auto;
    flex-wrap: wrap;
    align-items: start;
    gap: var(--space-2);
    min-width: 0;
  }

  .text {
    display: grid;
    flex: 1 1 14rem;
    min-width: 0;
  }
</style>

<!-- A condition that is not in the file yet. It only gets there with a text, as an empty one could fit every window. -->
<script lang="ts">
  import Button from "../../components/Button.svelte";
  import type { Condition, ConditionChoices } from "../../settings/rules";
  import ConditionFields from "./ConditionFields.svelte";

  /** What it needs. */
  interface Props {
    /** What komorebi allows. */
    choices: ConditionChoices;
    /** Called with the finished condition. */
    onadd: (condition: Condition) => void;
    /** Called when the user doesn't want it any more. */
    oncancel: () => void;
  }

  const { choices, onadd, oncancel }: Props = $props();
  let condition = $state.raw<Condition>({ kind: "Exe", comparison: "Equals", text: "" });

  /**
   * Changes a part of the condition.
   *
   * @param part - The part.
   */
  function change(part: Partial<Condition>): void {
    condition = { ...condition, ...part };
  }

  /** Passes the condition on if it has a text. */
  function add(): void {
    if (condition.text !== "") onadd(condition);
  }
</script>

<!-- A form, so that Enter in the text finishes it -->
<form
  {@attach (form: HTMLElement) => {
    form.querySelector("input")?.focus();
  }}
  onsubmit={(event) => {
    event.preventDefault();
    add();
  }}
>
  <ConditionFields
    {choices}
    {condition}
    oninput={(text: string) => {
      change({ text });
    }}
    onchange={change}
  />
  <div>
    <Button isDisabled={condition.text === ""} onclick={add}>Add</Button>
    <Button onclick={oncancel}>Cancel</Button>
  </div>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-2);
  }

  div {
    display: flex;
    gap: var(--space-2);
  }
</style>

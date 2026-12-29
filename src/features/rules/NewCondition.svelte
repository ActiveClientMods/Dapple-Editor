<!-- A condition that is not in the file yet. It only gets there with a text, as an empty one could fit every window. -->
<script lang="ts">
  import AppWindow from "@lucide/svelte/icons/app-window";
  import type { OpenWindow } from "../../backend/generated/OpenWindow";
  import Button from "../../components/Button.svelte";
  import { type Condition, type ConditionChoices, textOf } from "../../settings/rules";
  import ConditionFields from "./ConditionFields.svelte";
  import WindowPicker from "./WindowPicker.svelte";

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
  let form = $state<HTMLElement>();
  let isPicking = $state(false);

  /** The window that the text comes from, until the user writes another one. */
  let picked = $state.raw<OpenWindow>();

  /**
   * Changes a part of the condition. After picking a window, its text follows what is compared.
   *
   * @param part - The part.
   */
  function change(part: Partial<Condition>): void {
    if (part.text !== undefined) picked = undefined;
    const text = picked && part.kind !== undefined ? { text: textOf(picked, part.kind) ?? "" } : {};
    condition = { ...condition, ...part, ...text };
  }

  /**
   * Takes the text from a window.
   *
   * @param window - The window.
   */
  function pick(window: OpenWindow): void {
    const text = textOf(window, condition.kind);
    condition = { ...condition, ...(text === undefined ? { kind: "Exe", text: window.exe } : { text }) };
    picked = window;
    isPicking = false;
    form?.querySelector("input")?.focus();
  }

  /** Passes the condition on if it has a text. */
  function add(): void {
    if (condition.text !== "") onadd(condition);
  }
</script>

<!-- A form, so that Enter in the text finishes it -->
<form
  bind:this={form}
  {@attach (element: HTMLElement) => {
    element.querySelector("input")?.focus();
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
    <Button
      icon={AppWindow}
      isOpen={isPicking}
      onclick={() => {
        isPicking = !isPicking;
      }}
    >
      Pick a window
    </Button>
  </div>
  {#if isPicking}<WindowPicker onpick={pick} />{/if}
</form>

<style>
  form {
    display: grid;
    gap: var(--space-2);
  }

  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>

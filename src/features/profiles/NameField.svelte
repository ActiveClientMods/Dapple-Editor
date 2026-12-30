<!-- A field for the name of a profile, with a button that uses it. A name that isn't allowed stays with the reason. -->
<script lang="ts">
  import { type Snippet, untrack } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import Button from "../../components/Button.svelte";
  import TextField from "../../components/TextField.svelte";

  /** What the field needs. */
  interface Props {
    /** The id of the element that says what the name is for. */
    labelledby: string;
    /** The name at first. */
    start?: string;
    /** The text of the button. */
    action: string;
    /** Gets the element where the name is written. */
    attachment?: Attachment<HTMLInputElement>;
    /** Other buttons after the first one. */
    children?: Snippet;
    /** Uses the name, without spaces around it. Returns why that isn't possible. */
    onname: (name: string) => Promise<string | undefined>;
  }

  const { labelledby, start = "", action, attachment, children, onname }: Props = $props();
  let name = $state(untrack(() => start));
  let problem = $state<string>();

  /** Uses the name. Afterwards the field is as at first. */
  async function use(): Promise<void> {
    problem = await onname(name.trim());
    if (problem === undefined) name = start;
  }
</script>

<!-- A form, so that Enter in the field does the same as the button -->
<form
  onsubmit={(event) => {
    event.preventDefault();
    void use();
  }}
>
  <TextField
    value={name}
    {labelledby}
    {problem}
    {...attachment && { attachment }}
    oninput={(text: string) => {
      name = text;
      problem = undefined;
    }}
    onchange={() => undefined}
  />
  <Button onclick={() => void use()}>{action}</Button>
  {@render children?.()}
</form>

<style>
  form {
    --problem-side: span-right;

    display: flex;
    gap: var(--space-2);
    min-width: 0;
  }
</style>

<!-- A field for text. A text that isn't allowed stays in it with the reason, and is not passed on. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Attachment } from "svelte/attachments";

  /** What the field needs. */
  interface Props {
    /** The text. Without one, the field is empty. */
    value: string | undefined;
    /** The id of the element with its name. */
    labelledby: string;
    /** Shown while the field is empty. */
    placeholder?: string;
    /** Whether the text comes from the settings file and is no usual writing. */
    isFile?: boolean;
    /** What is written into it. */
    type?: "text" | "number";
    /** Something inside of the field before the text, for example a colour. */
    before?: Snippet;
    /** The same after the text. */
    after?: Snippet;
    /** Gets the element where the text is written. */
    attachment?: Attachment<HTMLInputElement>;
    /** Says why a text isn't allowed. */
    check?: (text: string) => string | undefined;
    /** Called with the text while it is written, also when it isn't allowed. */
    oninput?: (text: string) => void;
    /** Called with a new text when the field is left or Enter is pressed. */
    onchange: (text: string) => void;
  }

  const {
    value,
    labelledby,
    placeholder = "",
    isFile = false,
    type = "text",
    before,
    after,
    attachment,
    check = () => undefined,
    oninput,
    onchange,
  }: Props = $props();
  const id = $props.id();

  /** Why the text in the field isn't allowed, together with the value that was there before. */
  let refused = $state.raw<{ reason: string; value: string | undefined }>();
  // Another value from outside, for example after undoing, makes the old reason pointless
  const reason = $derived(refused?.value === value ? refused?.reason : undefined);

  /**
   * Passes a text on if it is allowed.
   *
   * @param text - The text.
   */
  function take(text: string): void {
    const why = check(text);
    refused = why === undefined ? undefined : { reason: why, value };
    if (why === undefined && text !== value) onchange(text);
  }
</script>

<span class={["field", { number: type === "number" }]}>
  <span class={["frame", { wrong: reason !== undefined }]}>
    {@render before?.()}
    <input
      {type}
      step={type === "number" ? "any" : undefined}
      value={value ?? ""}
      {placeholder}
      class={{ file: isFile }}
      spellcheck="false"
      autocomplete="off"
      aria-labelledby={labelledby}
      aria-invalid={reason !== undefined}
      aria-describedby={reason === undefined ? undefined : id}
      oninput={(event) => oninput?.(event.currentTarget.value)}
      onchange={(event) => {
        take(event.currentTarget.value);
      }}
      {@attach attachment}
    />
    {@render after?.()}
  </span>
  {#if reason}<span class="reason" {id} role="alert">{reason}</span>{/if}
</span>

<style>
  .field {
    display: grid;
    flex: 1 1 auto;
    gap: var(--space-1);
    min-width: 0;
  }

  .frame {
    display: flex;
    overflow: hidden;
    min-height: var(--control);
    border: 1px solid var(--control-rule);
    border-radius: var(--radius);
    background: var(--sheet);
  }

  .frame:hover {
    border-color: var(--text-muted);
  }

  .frame:has(input:focus-visible) {
    outline: 2px solid var(--action);
    outline-offset: 2px;
  }

  .wrong {
    border-color: var(--danger);
  }

  input {
    flex: 1 1 0;
    width: 0;
    min-height: 0;
    border: 0;
    border-radius: 0;
    background: none;
    outline: none;
    text-overflow: ellipsis;
  }

  /* Dapple has its own arrows, as those of the browser have their own look and their own steps */
  input[type="number"] {
    appearance: textfield;
    font-variant-numeric: tabular-nums;
  }

  input::-webkit-inner-spin-button {
    display: none;
  }

  .file {
    font: var(--type-file);
  }

  .number {
    flex: 0 1 auto;
    width: var(--number);
    max-width: 100%;
  }

  .reason {
    color: var(--danger);
    font: var(--type-small);
  }
</style>

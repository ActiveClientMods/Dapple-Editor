<!-- A field for text. A text that isn't allowed stays in it with the reason, and is not passed on. -->
<script lang="ts">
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
    /** Which keyboard and arrows the field gets. */
    type?: "text" | "number";
    /** The step of the arrows of a number. */
    step?: number | "any";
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
    step,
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

<span class="field">
  <input
    {type}
    {step}
    value={value ?? ""}
    {placeholder}
    class={{ file: isFile, number: type === "number" }}
    spellcheck="false"
    autocomplete="off"
    aria-labelledby={labelledby}
    aria-invalid={reason !== undefined}
    aria-describedby={reason === undefined ? undefined : id}
    oninput={(event) => oninput?.(event.currentTarget.value)}
    onchange={(event) => {
      take(event.currentTarget.value);
    }}
  />
  {#if reason}<span class="reason" {id} role="alert">{reason}</span>{/if}
</span>

<style>
  .field {
    display: grid;
    flex: 1 1 auto;
    gap: var(--space-1);
    min-width: 0;
  }

  .file {
    font: var(--type-file);
  }

  .number {
    width: 8rem;
  }

  .reason {
    color: var(--danger);
    font: var(--type-small);
  }
</style>

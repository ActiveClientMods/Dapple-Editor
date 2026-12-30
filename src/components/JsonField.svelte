<!-- A field for a value that has no better one. It takes any JSON. -->
<script lang="ts">
  import FieldProblem from "./FieldProblem.svelte";

  /** What the field needs. */
  interface Props {
    /** The value as JSON. Without one, the field is empty. */
    value: string | undefined;
    /** The id of the element with its name. */
    labelledby: string;
    /** Called with other JSON when the field is left. It can always be read. */
    onchange: (value: string) => void;
  }

  const { value, labelledby, onchange }: Props = $props();
  const id = $props.id();

  /** What was in the settings when something was written that is no JSON. */
  let refused = $state.raw<{ value: string | undefined }>();
  // Another value from outside, for example after undoing, makes the old complaint pointless
  const isWrong = $derived(refused !== undefined && refused.value === value);

  /**
   * Passes a text on if it is JSON.
   *
   * @param text - The text.
   */
  function take(text: string): void {
    try {
      JSON.parse(text);
      refused = undefined;
      if (text !== value) onchange(text);
    } catch {
      refused = { value };
    }
  }
</script>

<div>
  <textarea
    rows={Math.min((value ?? "").split("\n").length, 12)}
    value={value ?? ""}
    placeholder="Not set"
    spellcheck="false"
    aria-labelledby={labelledby}
    aria-invalid={isWrong}
    aria-describedby={isWrong ? id : undefined}
    onchange={(event) => {
      take(event.currentTarget.value);
    }}></textarea>
  {#if isWrong}<FieldProblem {id} text="This is no JSON. Texts need quotation marks." />{/if}
</div>

<style>
  div {
    display: grid;
    anchor-scope: --field;
  }

  textarea {
    width: 100%;
    font: var(--type-file);
    resize: vertical;
    anchor-name: --field;
  }
</style>

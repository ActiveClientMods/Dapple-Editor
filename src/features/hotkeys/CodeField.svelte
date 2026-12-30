<!-- A field for code, as high as its lines. -->
<script lang="ts">
  import FieldProblem from "../../components/FieldProblem.svelte";

  /** What the field needs. */
  interface Props {
    /** Its name for screen readers. */
    name: string;
    /** The code. */
    text: string;
    /** Shown while there is no code. */
    example: string;
    /** The fewest lines that it shows. */
    least?: number;
    /** Why the last code isn't possible, as a sentence for the user. */
    problem: string | undefined;
    /** Called with other code. */
    onchange: (code: string) => void;
  }

  /** The most lines that it shows. */
  const MOST = 16;

  const { name, text, example, least = 2, problem, onchange }: Props = $props();
  const id = $props.id();
  const lines = $derived((text || example).split("\n").length);
</script>

<div>
  <textarea
    rows={Math.min(Math.max(lines, least), MOST)}
    value={text}
    placeholder={example}
    spellcheck="false"
    aria-label={name}
    aria-invalid={problem !== undefined}
    aria-describedby={problem === undefined ? undefined : id}
    onchange={(event) => {
      onchange(event.currentTarget.value);
    }}></textarea>
  {#if problem}<FieldProblem {id} text={problem} />{/if}
</div>

<style>
  div {
    display: grid;
    min-width: 0;
    anchor-name: --field;
    anchor-scope: --field;
    --problem-side: span-right;
  }

  textarea {
    width: 100%;
    font: var(--type-file);
    resize: vertical;
    tab-size: 4;
  }
</style>

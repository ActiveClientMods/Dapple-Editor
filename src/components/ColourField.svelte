<!-- A colour, chosen in the picker of the browser or written as text. -->
<script lang="ts">
  import { isHex, splitOpacity } from "./colour";
  import TextField from "./TextField.svelte";

  /** What the field needs. */
  interface Props {
    /** The colour, such as `#5c8a64`. */
    value: string | undefined;
    /** The id of the element with its name. */
    labelledby: string;
    /** Called with another colour. */
    onchange: (value: string) => void;
  }

  const { value, labelledby, onchange }: Props = $props();
  const parts = $derived(splitOpacity(value ?? ""));
</script>

<TextField
  {value}
  {labelledby}
  isFile
  placeholder="Not set"
  check={(text: string) => (isHex(text) ? undefined : "Write # and 3, 6 or 8 digits from 0 to f.")}
  {onchange}
>
  {#snippet before()}
    <span class={["swatch", { empty: value === undefined }]}>
      <input
        type="color"
        value={parts.colour}
        aria-labelledby={labelledby}
        onchange={(event) => {
          // The picker doesn't know opacity, so it stays as it was
          onchange(event.currentTarget.value + parts.opacity);
        }}
      />
    </span>
  {/snippet}
</TextField>

<style>
  .swatch {
    display: grid;
    flex-shrink: 0;
    overflow: hidden;
    align-self: center;
    width: 1.25rem;
    height: 1.25rem;
    margin-inline-start: var(--space-2);
    border: 1px solid var(--control-rule);
    border-radius: var(--radius-inner);
  }

  .swatch:focus-within {
    outline: 2px solid var(--action);
    outline-offset: 2px;
  }

  input {
    width: 100%;
    height: 100%;
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 0;
    cursor: pointer;
    outline: none;
  }

  input::-webkit-color-swatch-wrapper {
    padding: 0;
  }

  input::-webkit-color-swatch {
    border: 0;
  }

  .empty input {
    opacity: 0;
  }
</style>

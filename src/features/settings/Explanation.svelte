<!-- An explanation from komorebi. Names of settings in it look like those in the file. -->
<script lang="ts">
  import { toPieces } from "../../settings/words";

  /** What it shows. */
  interface Props {
    /** The text, with names in backticks. */
    text: string;
  }

  const { text }: Props = $props();
  const pieces = $derived(toPieces(text));
</script>

<p>
  {#each pieces as piece, index (index)}{#if piece.isCode}<code>{piece.text}</code>{:else}{piece.text}{/if}{/each}
</p>

<style>
  p {
    max-width: var(--line-length);
    color: var(--text-muted);
    overflow-wrap: anywhere;
    white-space: pre-line;
  }
</style>

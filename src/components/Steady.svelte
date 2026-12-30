<!-- A text that changes, for example a number that goes up. It always has the width of its longest form, so nothing beside it moves. -->
<script lang="ts">
  /** What it shows. */
  interface Props {
    /** The text. */
    text: string;
    /** The longest form that it usually has. */
    longest: string;
  }

  const { text, longest }: Props = $props();
</script>

<span data-longest={longest}>{text}</span>

<style>
  span {
    display: inline-grid;
    justify-items: center;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  /* It has the width, but no height, and nobody reads it */
  span::after {
    visibility: hidden;
    overflow: hidden;
    height: 0;
    content: attr(data-longest) / "";
  }
</style>

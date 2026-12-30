<!--
  Why a field refuses what was written. It floats below the part of the field with the anchor `--field`, so nothing
  moves when it appears. Fields are mostly at the right edge, so it grows to the left. One at the left edge sets
  `--problem-side` to `span-right`. As a popover, it isn't cut off by what is around the field.
-->
<script lang="ts">
  /** What it shows. */
  interface Props {
    /** The id, so that the field can name it as its description. */
    id: string;
    /** The reason. */
    text: string;
  }

  const { id, text }: Props = $props();
</script>

<span
  {id}
  role="alert"
  popover="manual"
  {@attach (element: HTMLElement) => {
    element.showPopover();
  }}
>
  {text}
</span>

<style>
  span {
    position-anchor: --field;
    position-area: bottom var(--problem-side, span-left);
    position-try-fallbacks: flip-inline, flip-block;
    /* It goes with its field when that is scrolled away */
    position-visibility: anchors-visible;
    inset: auto;
    width: max-content;
    max-width: 20rem;
    margin: 2px 0;
    padding: 0.125rem var(--space-2);
    border: 1px solid var(--danger);
    border-radius: var(--radius-inner);
    background: var(--raised);
    box-shadow: var(--shadow-small);
    color: var(--danger);
    font: var(--type-small);
  }
</style>

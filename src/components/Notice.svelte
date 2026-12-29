<!-- A sentence about a problem or a warning. Screen readers read a problem aloud as it appears. -->
<script lang="ts">
  import CircleAlert from "@lucide/svelte/icons/circle-alert";
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";

  /** What the notice shows. */
  interface Props {
    /** A `problem` stops something. With a `warning` it goes on. */
    kind?: "problem" | "warning";
    /** What happened and what to do. */
    text: string;
  }

  const { kind = "problem", text }: Props = $props();
  const Icon = $derived(kind === "problem" ? CircleAlert : TriangleAlert);
</script>

<p class={kind} role={kind === "problem" ? "alert" : undefined}>
  <Icon size="1rem" aria-hidden="true" />
  <span>{text}</span>
</p>

<style>
  p {
    display: flex;
    gap: var(--space-2);
    max-width: var(--line-length);
    /* The path of a file in the text can be copied */
    user-select: text;
  }

  p > :global(svg) {
    flex-shrink: 0;
    margin-block-start: 0.125rem;
  }

  span {
    overflow-wrap: anywhere;
  }

  .problem {
    color: var(--danger);
  }

  .warning {
    color: var(--warning);
  }
</style>

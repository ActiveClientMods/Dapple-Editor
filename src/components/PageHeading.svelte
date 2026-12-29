<!-- The title of a page and one sentence about it. -->
<script lang="ts">
  /** What the heading shows. */
  interface Props {
    /** The title of the page. */
    title: string;
    /** One sentence that says what the page is for. */
    summary: string;
  }

  const { title, summary }: Props = $props();
</script>

<header>
  <h1>{title}</h1>
  <p>{summary}</p>
</header>

<style>
  header {
    display: grid;
    gap: var(--space-1);
    max-width: var(--line-length);
  }

  h1 {
    font: var(--type-title);
  }

  p {
    color: var(--text-muted);
  }
</style>

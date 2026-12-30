<!-- The frame of a page with settings: its heading, and the way to one of its settings. -->
<script lang="ts">
  import { type Snippet, untrack } from "svelte";
  import { keepFocus } from "../../components/keep-focus";
  import PageHeading from "../../components/PageHeading.svelte";
  import type { SettingsPath } from "../../settings/values";
  import { reveal, setTarget } from "./target";

  /** What the frame needs. */
  interface Props {
    /** The title of the page. */
    title: string;
    /** One sentence that says what the page is for. */
    summary: string;
    /** The way to the setting that the page leads to when it appears. */
    target: SettingsPath;
    /** The settings. */
    children: Snippet;
  }

  const { title, summary, target, children }: Props = $props();
  setTarget(untrack(() => target));
</script>

<section
  {@attach (page: HTMLElement) => {
    untrack(() => {
      reveal(page, target);
    });
  }}
  {@attach keepFocus}
>
  <PageHeading {title} {summary} />
  {@render children()}
</section>

<style>
  section {
    display: grid;
    align-content: start;
    gap: var(--space-6);
    max-width: var(--page);
    margin-inline: auto;
    container: page / inline-size;
  }
</style>

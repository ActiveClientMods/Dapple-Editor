<!-- The whole window: the page, and the lower edge with what is needed on every page. -->
<script lang="ts">
  import type { Backend } from "./backend/backend";
  import PageHeading from "./components/PageHeading.svelte";
  import OpenLog from "./features/log/OpenLog.svelte";

  /** What the window needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Backend;
  }

  const { backend }: Props = $props();
</script>

<div class="window">
  <main>
    <PageHeading title="Dapple" summary="A visual settings editor for komorebi." />
  </main>
  <footer>
    <OpenLog openLog={() => backend.openLog()} />
  </footer>
</div>

<style>
  .window {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    height: 100vh;
  }

  main {
    overflow: auto;
    padding: var(--space-8);
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-2) var(--space-4);
    border-top: 1px solid var(--rule);
    background: var(--side);
  }
</style>

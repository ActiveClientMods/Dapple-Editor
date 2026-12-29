<!-- The whole window. -->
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

<main>
  <PageHeading title="Dapple" summary="A visual settings editor for komorebi." />
</main>
<footer>
  <OpenLog openLog={() => backend.openLog()} />
</footer>

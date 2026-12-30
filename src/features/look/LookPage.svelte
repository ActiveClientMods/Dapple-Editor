<!-- A page with settings for the look, with a picture of what they do. -->
<script lang="ts">
  import type { ComponentProps } from "svelte";
  import type { Focus } from "../../settings/look";
  import SettingsPage from "../settings/SettingsPage.svelte";
  import LookPreview from "./LookPreview.svelte";

  /** What the page needs. */
  interface Props extends ComponentProps<typeof SettingsPage> {
    /** What has the focus in the picture at first. */
    start: Focus;
  }

  const { start, ...page }: Props = $props();
</script>

<SettingsPage {...page}>
  {#snippet preview()}<LookPreview editor={page.editor} {start} />{/snippet}
</SettingsPage>

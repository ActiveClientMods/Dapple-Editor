<!-- Takes a setting out of the file, so that its default counts again. The place stays when it already does. -->
<script lang="ts">
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import type { Setting } from "../../backend/generated/Setting";
  import IconButton from "../../components/IconButton.svelte";
  import { canGoBack } from "../../settings/going-back";
  import type { SettingsPath } from "../../settings/values";
  import { toWords } from "../../settings/words";
  import type { Editor } from "../../state/editor.svelte";

  /** What the button needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the setting. */
    path: SettingsPath;
    /** The setting. */
    setting: Setting;
  }

  const { editor, path, setting }: Props = $props();
  const isShown = $derived(canGoBack(setting, path, editor.valueAt(path), editor.settings));
  const verb = $derived(setting.default === null ? "Remove" : "Use default");
</script>

<div>
  {#if isShown}
    <IconButton
      icon={RotateCcw}
      label={`${verb}: ${toWords(setting.name)}`}
      onclick={() => {
        editor.remove(path);
      }}
    />
  {/if}
</div>

<style>
  div {
    position: relative;
    width: var(--control);
  }
</style>

<!-- The page with the animations, with a preview that plays them. -->
<script lang="ts">
  import type { ComponentProps } from "svelte";
  import type { Setting } from "../../backend/generated/Setting";
  import SettingsPage from "../settings/SettingsPage.svelte";
  import AnimationPreview from "./AnimationPreview.svelte";

  /** What the page needs. */
  interface Props extends ComponentProps<typeof SettingsPage> {
    /** Its settings. */
    settings: readonly Setting[];
  }

  const { settings, ...page }: Props = $props();

  /**
   * Puts what turns everything on before the rest.
   *
   * @param setting - The setting with the animations.
   * @returns The same setting in this order.
   */
  function startWithSwitch(setting: Setting): Setting {
    if (setting.kind.kind !== "group") return setting;
    const inside = setting.kind.settings.toSorted((a, b) => Number(b.isRequired) - Number(a.isRequired));
    return { ...setting, kind: { ...setting.kind, settings: inside } };
  }
</script>

<SettingsPage {...page} settings={settings.map(startWithSwitch)}>
  {#snippet preview()}<AnimationPreview editor={page.editor} />{/snippet}
</SettingsPage>

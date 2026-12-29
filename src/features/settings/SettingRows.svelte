<!-- Settings one below the other. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Setting } from "../../backend/generated/Setting";
  import type { SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import SettingRow from "./SettingRow.svelte";

  /** What it needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the group with the settings. */
    path: SettingsPath;
    /** The settings. */
    settings: readonly Setting[];
    /** Fields instead of the usual ones, under the name of their setting. They get the id of the element with it. */
    fields?: Readonly<Record<string, Snippet<[string]>>>;
  }

  const { editor, path, settings, fields = {} }: Props = $props();

  /**
   * Tells whether a setting is worth a line.
   *
   * @param setting - The setting.
   * @returns False for a fixed value, and for something outdated that nobody uses.
   */
  function isShown(setting: Setting): boolean {
    const isFixed = setting.isRequired && setting.kind.kind === "choice" && setting.kind.choices.length === 1;
    return !isFixed && (!setting.isOutdated || editor.valueAt([...path, setting.name]) !== undefined);
  }

  const shown = $derived(settings.filter(isShown));
</script>

<ul>
  {#each shown as setting (setting.name)}
    <li><SettingRow {editor} path={[...path, setting.name]} {setting} own={fields[setting.name]} /></li>
  {/each}
</ul>

<style>
  li + li {
    border-block-start: 1px solid var(--rule);
  }
</style>

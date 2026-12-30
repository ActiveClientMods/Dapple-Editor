<!-- A page with settings. A page with only one group shows what is in it. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Setting } from "../../backend/generated/Setting";
  import Sheet from "../../components/Sheet.svelte";
  import type { SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import PageFrame from "./PageFrame.svelte";
  import SettingRow from "./SettingRow.svelte";
  import SettingRows from "./SettingRows.svelte";
  import WithPreview from "./WithPreview.svelte";

  /** What the page needs. */
  interface Props {
    /** Its title. */
    title: string;
    /** One sentence that says what it is for. */
    summary: string;
    /** Changes the settings. */
    editor: Editor;
    /** Its settings. */
    settings: readonly Setting[];
    /** Names in the file that komorebi doesn't know. */
    unknown?: readonly string[];
    /** The way to the setting that the page leads to when it appears. */
    target?: SettingsPath;
    /** Shows what the settings do. */
    preview?: Snippet;
  }

  const { title, summary, editor, settings, unknown = [], target = [], preview }: Props = $props();
  const [only, ...others] = $derived(settings);
  const group = $derived(only?.kind.kind === "group" && others.length === 0 ? only.kind.settings : undefined);

  /**
   * Describes a name that komorebi doesn't know.
   *
   * @param name - The name.
   * @returns A description that allows any value.
   */
  function describeUnknown(name: string): Setting {
    return {
      name,
      description: null,
      default: null,
      isOutdated: false,
      isRequired: false,
      acceptsNull: true,
      kind: { kind: "other" },
    };
  }
</script>

{#snippet rows()}
  {#if only && group}
    <Sheet><SettingRows {editor} path={[only.name]} settings={group} /></Sheet>
  {:else if settings.length > 0}
    <Sheet><SettingRows {editor} path={[]} {settings} /></Sheet>
  {/if}
{/snippet}

<PageFrame {title} {summary} {target}>
  {#if preview}
    <WithPreview {preview}>{@render rows()}</WithPreview>
  {:else}
    {@render rows()}
  {/if}
  {#if unknown.length > 0}
    <section>
      <h2>Unknown to komorebi</h2>
      <p>The installed komorebi ignores these names. They may be misspelled, or belong to another version.</p>
      <Sheet>
        {#each unknown as name (name)}
          <SettingRow {editor} path={[name]} setting={describeUnknown(name)} />
        {/each}
      </Sheet>
    </section>
  {/if}
</PageFrame>

<style>
  section {
    display: grid;
    gap: var(--space-2);
  }

  h2 {
    font: var(--type-heading);
  }

  p {
    max-width: var(--line-length);
    color: var(--text-muted);
  }
</style>

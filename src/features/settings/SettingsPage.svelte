<!-- A page with settings. A page with only one group shows what is in it. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Setting } from "../../backend/generated/Setting";
  import PageHeading from "../../components/PageHeading.svelte";
  import type { SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import SettingRow from "./SettingRow.svelte";
  import SettingRows from "./SettingRows.svelte";
  import { reveal, setTarget } from "./target";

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
  }

  const { title, summary, editor, settings, unknown = [], target = [] }: Props = $props();
  setTarget(untrack(() => target));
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

<section
  {@attach (page: HTMLElement) => {
    untrack(() => {
      reveal(page, target);
    });
  }}
>
  <PageHeading {title} {summary} />
  {#if only && group}
    <SettingRows {editor} path={[only.name]} settings={group} />
  {:else}
    <SettingRows {editor} path={[]} {settings} />
  {/if}
  {#if unknown.length > 0}
    <div>
      <h2>Unknown to komorebi</h2>
      <p>The installed komorebi ignores these names. They may be misspelled, or belong to another version.</p>
      {#each unknown as name (name)}
        <SettingRow {editor} path={[name]} setting={describeUnknown(name)} />
      {/each}
    </div>
  {/if}
</section>

<style>
  section {
    display: grid;
    align-content: start;
    gap: var(--space-6);
    max-width: 56rem;
    container: page / inline-size;
  }

  h2 {
    font: var(--type-heading);
  }

  p {
    max-width: var(--line-length);
    color: var(--text-muted);
  }
</style>

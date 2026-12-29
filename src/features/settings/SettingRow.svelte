<!-- One setting: its name and explanation, its field, and what komorebi uses without it. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Setting } from "../../backend/generated/Setting";
  import ChangeMark from "../../components/ChangeMark.svelte";
  import Fold from "../../components/Fold.svelte";
  import Notice from "../../components/Notice.svelte";
  import type { SettingsPath } from "../../settings/values";
  import { mention, toWords } from "../../settings/words";
  import type { Editor } from "../../state/editor.svelte";
  import Explanation from "./Explanation.svelte";
  import Field from "./Field.svelte";
  import { getTarget, isAround, rowId } from "./target";

  /** What the row needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the setting. */
    path: SettingsPath;
    /** The setting. */
    setting: Setting;
    /** A field instead of the usual one. It gets the id of the element with the name. */
    own?: Snippet<[string]> | undefined;
  }

  /** Kinds whose field needs the whole width and can be closed. */
  const WIDE = ["list", "map", "group", "variants"];

  const { editor, path, setting, own }: Props = $props();
  const id = $props.id();
  const target = getTarget();
  const isWide = $derived(WIDE.includes(setting.kind.kind));
  const isSet = $derived(editor.valueAt(path) !== undefined);
  const isChanged = $derived(editor.isChanged(path));
</script>

{#snippet name()}
  <span class="name">
    {#if isChanged}<ChangeMark />{/if}
    <span {id}>{toWords(setting.name)}</span>
    <code>{setting.name}</code>
  </span>
{/snippet}

{#snippet fallback()}
  <span class="fallback">
    {#if setting.default !== null}
      {isSet ? `Default: ${mention(setting.default)}` : "Default"}
    {:else if !isSet}
      Not set
    {/if}
    {#if isSet && !setting.isRequired}
      <button
        type="button"
        aria-label={`${setting.default === null ? "Remove" : "Use default"}: ${toWords(setting.name)}`}
        onclick={() => {
          editor.remove(path);
        }}
      >
        {setting.default === null ? "Remove" : "Use default"}
      </button>
    {/if}
  </span>
{/snippet}

{#snippet about()}
  {#if setting.description && setting.description !== toWords(setting.name)}<Explanation
      text={setting.description}
    />{/if}
  {#if setting.isOutdated}<Notice kind="warning" text="komorebi calls this setting outdated." />{/if}
{/snippet}

{#snippet field()}
  {#if own}
    {@render own(id)}
  {:else}
    <Field {editor} {path} kind={setting.kind} fallback={setting.default} labelledby={id} />
  {/if}
{/snippet}

{#if isWide}
  <div class="wide" id={rowId(path)}>
    <div class="line">
      <Fold
        isOpen={setting.kind.kind === "variants" || (path.length === 1 && isSet) || isAround(path, target)}
        title={name}
      >
        <div class="inside">
          {@render about()}
          {@render field()}
        </div>
      </Fold>
    </div>
    <div class="aside">{@render fallback()}</div>
  </div>
{:else}
  <div class="row" id={rowId(path)}>
    <div class="about">
      {@render name()}
      {@render about()}
    </div>
    <div class="field">
      {@render field()}
      {@render fallback()}
    </div>
  </div>
{/if}

<style>
  .row {
    display: grid;
    grid-template-columns: minmax(12rem, 1fr) minmax(14rem, 1fr);
    gap: var(--space-2) var(--space-8);
    padding-block: var(--space-4);
  }

  .wide {
    position: relative;
    padding-block: var(--space-3);
  }

  /* The button stays on the line with the name, also when what is below is open */
  .aside {
    position: absolute;
    inset-block-start: var(--space-4);
    inset-inline-end: 0;
  }

  .line,
  .about,
  .field {
    display: grid;
    align-content: start;
    justify-items: start;
    gap: var(--space-1);
    min-width: 0;
  }

  .line {
    justify-items: stretch;
  }

  .line > :global(button) {
    justify-self: start;
  }

  .inside {
    display: grid;
    gap: var(--space-2);
  }

  .name {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-2);
    font: var(--type-control);
  }

  .name code {
    color: var(--text-muted);
  }

  .fallback {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-3);
    color: var(--text-muted);
    font: var(--type-small);
  }

  .fallback button {
    padding: 0;
    border: 0;
    border-radius: var(--radius-inner);
    background: none;
    color: var(--action);
    font: var(--type-small);
    text-decoration: underline;
    text-underline-offset: 0.2em;
  }

  .fallback button:hover {
    color: var(--action-hover);
  }

  @container page (width < 38rem) {
    .row {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>

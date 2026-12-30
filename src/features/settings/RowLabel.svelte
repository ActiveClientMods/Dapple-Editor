<!-- What a row says about its setting: the name, the name in the file, an explanation, and the default if it has another value. -->
<script lang="ts">
  import type { JsonValue } from "../../backend/generated/serde_json/JsonValue";
  import type { Setting } from "../../backend/generated/Setting";
  import ChangeMark from "../../components/ChangeMark.svelte";
  import Notice from "../../components/Notice.svelte";
  import { isSame } from "../../settings/values";
  import { mention, toWords } from "../../settings/words";
  import Explanation from "./Explanation.svelte";

  /** What the label needs. */
  interface Props {
    /** The id for the element with the name. */
    id: string;
    /** The setting. */
    setting: Setting;
    /** What the file has for it. */
    value: JsonValue | undefined;
    /** Whether saving would change it. */
    isChanged: boolean;
    /** Whether the row is open. Only needed if it can be opened. */
    isOpen?: boolean;
    /** Opens and closes the row. */
    ontoggle?: () => void;
  }

  const { id, setting, value, isChanged, isOpen, ontoggle }: Props = $props();
  const words = $derived(toWords(setting.name));
</script>

<div class="label">
  <span class="name">
    {#if isChanged}<ChangeMark />{/if}
    {#if ontoggle}
      <button type="button" aria-expanded={isOpen} onclick={ontoggle}><span {id}>{words}</span></button>
    {:else}
      <span {id}>{words}</span>
    {/if}
    <code>{setting.name}</code>
  </span>
  {#if setting.description && setting.description !== words}<Explanation text={setting.description} />{/if}
  {#if value !== undefined && setting.default !== null && !isSame(value, setting.default)}
    <span class="default">Default: {mention(setting.default)}</span>
  {/if}
  {#if setting.isOutdated}<Notice kind="warning" text="komorebi calls this setting outdated." />{/if}
</div>

<style>
  .label {
    display: grid;
    gap: var(--space-1);
    min-width: 0;
  }

  .name {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-2);
    font: var(--type-control);
  }

  button {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    text-align: start;
  }

  /* The whole line opens and closes the row */
  button::after {
    position: absolute;
    inset: 0;
    content: "";
  }

  button:focus-visible {
    outline: none;
  }

  button:focus-visible::after {
    border-radius: var(--radius);
    outline: 2px solid var(--action);
    outline-offset: -2px;
  }

  .default,
  code {
    min-width: 0;
    color: var(--text-muted);
    font: var(--type-small);
    overflow-wrap: anywhere;
  }

  code {
    font-family: var(--family-file);
  }
</style>

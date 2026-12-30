<!-- What a setting is called in the file, unless the user doesn't want to see it. -->
<script lang="ts">
  import { getPreferences } from "../preferences/preferences";

  /** What it shows. */
  interface Props {
    /** The name. */
    name: string;
  }

  const { name }: Props = $props();
  const preferences = getPreferences();
</script>

{#if preferences.chosen.showsNames}<code>{name}</code>{/if}

<style>
  code {
    min-width: 0;
    color: var(--text-muted);
    font: var(--type-small);
    font-family: var(--family-file);
    overflow-wrap: anywhere;
  }
</style>

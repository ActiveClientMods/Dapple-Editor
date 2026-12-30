<!-- The page for Dapple itself. Each change counts at once and never touches the settings of komorebi. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Backend } from "../../backend/backend";
  import type { Preferences } from "../../backend/generated/Preferences";
  import Choices from "../../components/Choices.svelte";
  import Notice from "../../components/Notice.svelte";
  import NumberField from "../../components/NumberField.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import Switch from "../../components/Switch.svelte";
  import { PREFERENCES } from "../../settings/pages";
  import OpenLog from "../log/OpenLog.svelte";
  import type { ColourTheme } from "../../backend/generated/ColourTheme";
  import ThemePicker from "./ThemePicker.svelte";
  import PreferenceRow from "./PreferenceRow.svelte";
  import { getPreferences } from "./preferences";

  /** What the page needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Pick<Backend, "openLog">;
  }

  /** Light or dark. */
  const APPEARANCES: readonly { name: Preferences["appearance"]; text: string }[] = [
    { name: "windows", text: "Like Windows" },
    { name: "light", text: "Light" },
    { name: "dark", text: "Dark" },
  ];

  /** Which file is open after the start. */
  const START_FILES: readonly { name: Preferences["startFile"]; text: string }[] = [
    { name: "komorebi", text: "komorebi's file" },
    { name: "last", text: "The last one" },
  ];

  /** The fewest and the most backups that Dapple keeps, as in the Rust part. */
  const BACKUP_LIMITS = { smallest: 1, largest: 100 };

  const { backend }: Props = $props();
  const preferences = getPreferences();
  const { appearance, theme, showsChanges, showsNames, startFile, keptBackups } = $derived(preferences.chosen);

  // Something may have gone wrong since the start
  untrack(() => void preferences.load());
</script>

<div class="page">
  <PageHeading title={PREFERENCES} summary="How Dapple itself looks and works. A change counts at once." />
  {#if preferences.failure}<Notice text={preferences.failure} />{/if}

  <section>
    <h2>Look</h2>
    <Sheet>
      <PreferenceRow name="Light or dark" explanation="Which side of the theme this window shows.">
        {#snippet field()}
          <Choices
            legend="Light or dark"
            isLegendHidden
            choices={APPEARANCES}
            chosen={appearance}
            onchange={(name: Preferences["appearance"]) => void preferences.change({ appearance: name })}
          />
        {/snippet}
      </PreferenceRow>
      <PreferenceRow name="Theme" explanation="Each one has a light and a dark side." isWide>
        {#snippet field(id)}
          <ThemePicker
            chosen={theme}
            labelledby={id}
            onchange={(name: ColourTheme) => void preferences.change({ theme: name })}
          />
        {/snippet}
      </PreferenceRow>
      <PreferenceRow
        name="Names in the file"
        explanation="Shows what each setting is called in the settings file, next to its name."
      >
        {#snippet field(id)}
          <Switch
            isOn={showsNames}
            labelledby={id}
            onchange={(isOn: boolean) => void preferences.change({ showsNames: isOn })}
          />
        {/snippet}
      </PreferenceRow>
    </Sheet>
  </section>

  <section>
    <h2>Editing</h2>
    <Sheet>
      <PreferenceRow
        name="Show changes in komorebi"
        explanation="Borders, transparency, paddings and layouts change while you edit. The settings file only changes when you save. If you don't, the old look comes back."
      >
        {#snippet field(id)}
          <Switch
            isOn={showsChanges}
            labelledby={id}
            onchange={(isOn: boolean) => void preferences.change({ showsChanges: isOn })}
          />
        {/snippet}
      </PreferenceRow>
    </Sheet>
  </section>

  <section>
    <h2>Files</h2>
    <Sheet>
      <PreferenceRow
        name="File at the start"
        explanation="Choose the last one if you start komorebi with a file of your own. If that one is gone, komorebi's file opens."
      >
        {#snippet field()}
          <Choices
            legend="File at the start"
            isLegendHidden
            choices={START_FILES}
            chosen={startFile}
            onchange={(name: Preferences["startFile"]) => void preferences.change({ startFile: name })}
          />
        {/snippet}
      </PreferenceRow>
      <PreferenceRow
        name="Backups to keep"
        explanation="For each file. When there are more, saving removes the oldest. The first backup doesn't count and stays until you delete it."
      >
        {#snippet field(id)}
          <NumberField
            value={keptBackups}
            labelledby={id}
            isWhole
            {...BACKUP_LIMITS}
            onchange={(count: number) => void preferences.change({ keptBackups: count })}
          />
        {/snippet}
      </PreferenceRow>
    </Sheet>
  </section>

  <section>
    <h2>About</h2>
    <Sheet>
      <PreferenceRow name={`Dapple ${preferences.version}`} explanation="Free and open source, under the MIT License.">
        {#snippet field()}{/snippet}
      </PreferenceRow>
      <PreferenceRow
        name="Log"
        explanation="Says what Dapple did, for when something goes wrong. It holds no settings and no titles of windows."
      >
        {#snippet field()}<OpenLog openLog={() => backend.openLog()} />{/snippet}
      </PreferenceRow>
    </Sheet>
  </section>
</div>

<style>
  .page {
    display: grid;
    align-content: start;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-6);
    max-width: var(--page);
    margin-inline: auto;
  }

  section {
    display: grid;
    gap: var(--space-2);
  }

  h2 {
    font: var(--type-heading);
  }
</style>

<!-- The page with the hotkeys from a script of AutoHotkey or a file for whkd. -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "../../components/Button.svelte";
  import { keepFocus } from "../../components/keep-focus";
  import Notice from "../../components/Notice.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import { PROGRAMS } from "../../hotkeys/programs";
  import { HOTKEYS } from "../../settings/pages";
  import type { Hotkeys } from "../../state/hotkeys.svelte";
  import Backups from "../backups/Backups.svelte";
  import FileText from "../file/FileText.svelte";
  import BrokenLines from "./BrokenLines.svelte";
  import HotkeyGroups from "./HotkeyGroups.svelte";

  /** What the page needs. */
  interface Props {
    /** The file, its changes, and what a hotkey can do. */
    hotkeys: Hotkeys;
  }

  const { hotkeys }: Props = $props();
  const { script, saving, commands, backend } = $derived(hotkeys);
  const content = $derived(script.file?.content);
  const program = $derived(PROGRAMS[hotkeys.program]);
  const mistake = $derived(content?.kind === "broken" ? content : undefined);

  $effect(() => {
    untrack(() => void hotkeys.open());
  });
</script>

<section {@attach keepFocus}>
  {#if script.file && content}
    <PageHeading
      title={HOTKEYS}
      summary={mistake ? "Dapple can edit the file as soon as it is corrected." : program.summary}
    />
    {#if mistake}<Notice text={mistake.message} />{/if}
    <div class="actions">
      <Button onclick={() => void script.openOutside()}>Show in folder</Button>
      <Button onclick={() => void script.readAgain()}>Read again</Button>
      <Button onclick={() => void script.choose()}>Choose another file</Button>
    </div>
    {#if commands.failure}<Notice text={commands.failure} />{/if}
    {#if content.kind === "editable"}
      {#if content.broken.length > 0}<BrokenLines {hotkeys} broken={content.broken} />{/if}
      <HotkeyGroups {hotkeys} groups={content.groups} />
    {:else}
      <div class="text">
        <FileText
          text={script.file.text}
          label="Text of the file"
          split={program.split}
          marks={new Map(content.line === null ? [] : [[content.line, "problem"]])}
          target={content.line === null ? undefined : { line: content.line }}
        />
      </div>
    {/if}
    <div class="backups">
      <h2>Backups of the file</h2>
      <Backups {backend} openFile={script} {saving} split={program.split} />
    </div>
  {:else if hotkeys.isKnown}
    <PageHeading
      title={HOTKEYS}
      summary="Dapple edits the hotkeys in a script of AutoHotkey 2 or in a file for whkd. It looks for one that runs, for komorebi.ahk in the folder of your settings and in your user folder, and for whkdrc in the folder .config."
    />
    {#if script.steps.failure}<Notice text={script.steps.failure} />{:else}<p>It found none.</p>{/if}
    <div class="actions">
      <Button look="primary" onclick={() => void script.choose()}>Choose a file</Button>
      <Button onclick={() => void script.find()}>Look again</Button>
    </div>
  {/if}
</section>

<style>
  section {
    display: grid;
    align-content: start;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-6);
    max-width: var(--page);
    margin-inline: auto;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  /* The reason above it stays in sight, also with a long script */
  .text {
    display: flex;
    flex-direction: column;
    max-height: 24rem;
  }

  .backups {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    padding-block-start: var(--space-6);
    border-block-start: 1px solid var(--rule);
  }

  h2 {
    font: var(--type-heading);
  }

  p {
    color: var(--text-muted);
  }
</style>

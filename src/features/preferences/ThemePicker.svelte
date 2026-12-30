<!-- Chooses the colours of the window. Each theme is shown by a small window in its own colours. -->
<script lang="ts">
  import type { ColourTheme } from "../../backend/generated/ColourTheme";

  /** What the picker needs. */
  interface Props {
    /** The theme that counts. */
    chosen: ColourTheme;
    /** The id of the element with the name of the setting. */
    labelledby: string;
    /** Called with another one. */
    onchange: (theme: ColourTheme) => void;
  }

  /** All themes. The neutral ones come first. */
  const THEMES: readonly { name: ColourTheme; text: string }[] = [
    { name: "plain", text: "Plain" },
    { name: "blue", text: "Blue" },
    { name: "leaf", text: "Leaf" },
    { name: "everforest", text: "Everforest" },
    { name: "tokyoNight", text: "Tokyo Night" },
    { name: "catppuccin", text: "Catppuccin" },
    { name: "gruvbox", text: "Gruvbox" },
    { name: "nord", text: "Nord" },
    { name: "rosePine", text: "Rosé Pine" },
  ];

  const { chosen, labelledby, onchange }: Props = $props();
  const id = $props.id();
</script>

<div class="themes" role="radiogroup" aria-labelledby={labelledby}>
  {#each THEMES as { name, text } (name)}
    <label>
      <input
        class="unseen"
        type="radio"
        name={id}
        value={name}
        checked={name === chosen}
        onchange={() => {
          onchange(name);
        }}
      />
      <span class="window" data-theme={name} aria-hidden="true">
        <span class="side"><span class="chosen"></span><span class="line"></span><span class="line"></span></span>
        <span class="sheet"><span class="name">Aa</span><span class="line"></span><span class="button"></span></span>
      </span>
      {text}
    </label>
  {/each}
</div>

<style>
  .themes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(7.5rem, 1fr));
    gap: var(--space-2);
  }

  label {
    position: relative;
    display: grid;
    gap: var(--space-1);
    padding: var(--space-2);
    border: 1px solid transparent;
    border-radius: var(--radius);
    color: var(--text-muted);
    font: var(--type-small);
    text-align: center;
    cursor: pointer;
  }

  label:hover {
    background: var(--hover);
  }

  label:has(:checked) {
    border-color: var(--action);
    background: var(--selected);
    color: var(--text);
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--action);
    outline-offset: 2px;
  }

  .window {
    display: grid;
    grid-template-columns: 1fr 2fr;
    overflow: hidden;
    height: 4rem;
    border: 1px solid var(--control-rule);
    border-radius: var(--radius-inner);
    background: var(--paper);
  }

  .side,
  .sheet {
    display: grid;
    align-content: start;
    gap: var(--space-1);
    padding: var(--space-1);
  }

  .side {
    border-inline-end: 1px solid var(--rule);
    background: var(--side);
  }

  .sheet {
    margin: var(--space-1);
    border: 1px solid var(--rule);
    border-radius: var(--radius-inner);
    background: var(--sheet);
  }

  .name {
    color: var(--text);
    font: var(--type-control);
    text-align: start;
  }

  .line {
    height: 0.1875rem;
    border-radius: var(--radius-inner);
    background: var(--text-muted);
  }

  .chosen {
    height: 0.5rem;
    border-radius: var(--radius-inner);
    background: var(--selected);
  }

  .button {
    justify-self: end;
    width: 1.5rem;
    height: 0.5rem;
    border-radius: var(--radius-inner);
    background: var(--action);
  }
</style>

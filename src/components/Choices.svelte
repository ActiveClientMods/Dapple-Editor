<!-- A few choices next to each other, one of which counts. -->
<script lang="ts" generics="Name extends string">
  /** One of the choices. */
  interface Choice {
    /** Its name. */
    name: Name;
    /** Its text. */
    text: string;
  }

  /** What it needs. */
  interface Props {
    /** What is chosen here. */
    legend: string;
    /** Whether only screen readers get `legend`, as the text beside it says the same. */
    isLegendHidden?: boolean;
    /** The choices. */
    choices: readonly Choice[];
    /** The chosen one. */
    chosen: Name;
    /** Called with another one. */
    onchange: (name: Name) => void;
  }

  const { legend, isLegendHidden = false, choices, chosen, onchange }: Props = $props();
  const id = $props.id();
</script>

<fieldset>
  <legend class={{ unseen: isLegendHidden }}>{legend}</legend>
  <div>
    {#each choices as { name, text } (name)}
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
        {text}
      </label>
    {/each}
  </div>
</fieldset>

<style>
  fieldset {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    float: inline-start;
    padding: 0;
    padding-inline-end: var(--space-3);
    color: var(--text-muted);
  }

  /* One groove, in which the chosen part lies on top */
  div {
    display: flex;
    flex-wrap: wrap;
    padding: 1px;
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    background: var(--hover);
  }

  label {
    position: relative;
    padding: 0.1875rem var(--space-3);
    border: 1px solid transparent;
    border-radius: 6px;
    color: var(--text-muted);
    cursor: pointer;
  }

  label:hover {
    color: var(--text);
  }

  label:has(:checked) {
    border-color: var(--action);
    background: var(--raised);
    box-shadow: var(--shadow-small);
    color: var(--text);
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--action);
    outline-offset: 2px;
  }
</style>

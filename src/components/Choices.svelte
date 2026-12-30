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
    /** The choices. */
    choices: readonly Choice[];
    /** The chosen one. */
    chosen: Name;
    /** Called with another one. */
    onchange: (name: Name) => void;
  }

  const { legend, choices, chosen, onchange }: Props = $props();
  const id = $props.id();
</script>

<fieldset>
  <legend>{legend}</legend>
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
</fieldset>

<style>
  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    float: inline-start;
    padding: 0;
    padding-inline-end: var(--space-2);
    color: var(--text-muted);
  }

  label {
    position: relative;
    padding: var(--space-1) var(--space-2);
    border: 1px solid transparent;
    border-radius: var(--radius);
    cursor: pointer;
  }

  label:hover {
    background: var(--hover);
  }

  label:has(:checked) {
    border-color: var(--action);
    background: var(--selected);
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--action);
    outline-offset: 2px;
  }
</style>

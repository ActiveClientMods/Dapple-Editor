<!-- Turns something on or off. The word next to it says the same, so nobody needs to know the colours. -->
<script lang="ts">
  /** What the switch needs. */
  interface Props {
    /** Whether it is on. Without a value, nobody chose yet. */
    isOn: boolean | undefined;
    /** The id of the element with its name. */
    labelledby: string;
    /** Called with the new state. */
    onchange: (isOn: boolean) => void;
  }

  const { isOn, labelledby, onchange }: Props = $props();
  const word = $derived(isOn === undefined ? "Not set" : isOn ? "On" : "Off");
</script>

<button
  type="button"
  role="switch"
  aria-checked={isOn ?? false}
  aria-labelledby={labelledby}
  onclick={() => {
    onchange(!isOn);
  }}
>
  <span class="track"><span class="knob"></span></span>
  {word}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) 0;
    border: 0;
    border-radius: var(--radius);
    background: none;
    color: var(--text);
    font: var(--type-body);
  }

  .track {
    width: 2.5rem;
    padding: 0.1875rem;
    border: 1px solid var(--control-rule);
    border-radius: 1rem;
    transition: opacity var(--fast) var(--ease);
  }

  .knob {
    display: block;
    width: 0.75rem;
    height: 0.75rem;
    border-radius: 50%;
    background: var(--control-rule);
    transition: transform var(--fast) var(--ease);
  }

  [aria-checked="true"] .track {
    border-color: var(--action);
    background: var(--action);
  }

  [aria-checked="true"] .knob {
    background: var(--on-action);
    transform: translateX(1.25rem);
  }
</style>

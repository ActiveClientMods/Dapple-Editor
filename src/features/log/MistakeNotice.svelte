<!-- Says that the window itself made a mistake, and leads to the log. -->
<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import OpenLog from "./OpenLog.svelte";

  /** What it needs. */
  interface Props {
    /** Opens the log file. */
    openLog: () => Promise<void>;
    /** What the user can do now. */
    text: string;
    /** The text of the button that goes on. */
    action: string;
    /** Goes on. */
    onaction: () => void;
  }

  const { openLog, text, action, onaction }: Props = $props();
</script>

<div>
  <Notice text={`Dapple made a mistake. ${text}`} />
  <span>
    <OpenLog {openLog} />
    <Button onclick={onaction}>{action}</Button>
  </span>
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-2) var(--space-3);
    border-block-start: 1px solid var(--rule);
    background: var(--side);
  }

  span {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>

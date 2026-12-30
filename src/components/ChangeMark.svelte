<!-- A dot before the name of something that has changes. It hangs to the left of it, so the name doesn't move. Screen
     readers say it as a word. The element around it has to be a flex box. -->
<!-- Without this, the type check would not know the component -->
<script lang="ts"></script>

<span class="mark"></span><span class="unseen">Changed:</span>

<style>
  .mark {
    position: absolute;
    align-self: center;
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: var(--action);
    transform: translateX(-0.75rem);
  }
</style>

<!-- A dot before the name of something that has changes. Screen readers say it as a word. -->
<!-- Without this, the type check would not know the component -->
<script lang="ts"></script>

<span class="mark"></span><span class="unseen">Changed:</span>

<style>
  .mark {
    display: inline-block;
    flex-shrink: 0;
    align-self: center;
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: var(--action);
  }
</style>

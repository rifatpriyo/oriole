<script lang="ts">
  // A shortcut drawn as keys.
  let { keys }: { keys: readonly string[] } = $props();
</script>

<span class="keycaps">
  {#each keys as key (key)}<kbd>{key}</kbd>{/each}
</span>

<style>
  .keycaps { display: inline-flex; flex: none; gap: 3px; }
  kbd {
    min-width: 18px;
    padding: 0 5px;
    border: 1px solid var(--border);
    /* A darker lower edge, so it reads as a key. */
    border-bottom-color: color-mix(in srgb, var(--border) 60%, var(--input));
    border-radius: 4px;
    color: var(--muted-foreground);
    font: inherit;
    font-size: var(--text-caption);
    font-variant-numeric: tabular-nums;
    line-height: 18px;
    text-align: center;
  }

  @media (forced-colors: active) {
    kbd { border-color: CanvasText; color: inherit; }
  }
</style>

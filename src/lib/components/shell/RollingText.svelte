<script lang="ts">
  // A short number that rolls when it changes: the old one leaves upwards and
  // the new one comes in from below. It is still when it first appears.
  import { drift } from '$lib/motion';

  let { text }: { text: string } = $props();
</script>

<span class="roll">
  {#key text}
    <span in:drift={{ y: 4, duration: 120 }} out:drift={{ y: -4, duration: 120 }}>{text}</span>
  {/key}
</span>

<style>
  .roll { display: inline-grid; justify-items: center; font-variant-numeric: tabular-nums; }
  .roll > span { grid-area: 1 / 1; white-space: nowrap; }
</style>

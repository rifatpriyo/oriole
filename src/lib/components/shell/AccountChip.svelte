<script lang="ts">
  // The small number on a service's icon that tells its accounts apart. Shown
  // only where the service has more than one. Decorative: the account's name
  // says the same. Place it with `bottom` and `right` on .account-chip.
  import { fade } from 'svelte/transition';
  import { easeOut } from '$lib/motion';

  let { position }: { position: number } = $props();
</script>

<span class="account-chip" aria-hidden="true" in:fade={{ duration: 160, easing: easeOut }}>{position}</span>

<style>
  .account-chip {
    position: absolute;
    right: -4px;
    bottom: -4px;
    min-width: 14px;
    height: 14px;
    border-radius: 999px;
    /* The colour of what lies behind the icon, so the chip cuts out of the logo. */
    background: var(--chip-surface, var(--rail));
    box-shadow: 0 0 0 1.5px var(--chip-surface, var(--rail));
    color: var(--muted-foreground);
    font-size: var(--text-badge);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    line-height: 14px;
    text-align: center;
    pointer-events: none;
  }

  @media (forced-colors: active) {
    .account-chip { outline: 1px solid ButtonText; background: ButtonFace; color: ButtonText; }
  }
</style>

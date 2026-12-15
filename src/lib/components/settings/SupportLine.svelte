<script lang="ts">
  // One quiet line about supporting the app, the last thing in About. The card
  // under the title bar's coffee button has the other, and there are no more.
  // See docs/DESIGN.md before making it any louder.
  import ArrowUpRightIcon from '@lucide/svelte/icons/arrow-up-right';
  import CoffeeIcon from '@lucide/svelte/icons/coffee';
  import { invoke } from '@tauri-apps/api/core';
  import { APP_NAME } from '$lib/brand';
  import { Button } from '$lib/components/ui/button';

  let error = $state('');

  async function open() {
    error = '';
    try {
      await invoke('open_link', { target: { kind: 'support' } });
    } catch (cause) {
      error = String(cause);
    }
  }
</script>

<div class="support">
  <span class="cup" aria-hidden="true"><CoffeeIcon size={16} strokeWidth={2} /></span>
  <div class="words">
    <p>Enjoying {APP_NAME}? If it's made your day a little calmer, you can buy me a coffee.</p>
    <Button variant="ghost" size="sm" class="coffee" onclick={open}>
      Buy me a coffee <ArrowUpRightIcon class="size-3" aria-hidden="true" />
    </Button>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <p class="caption">Totally optional. {APP_NAME} stays free, with every feature.</p>
  </div>
</div>

<style>
  .support {
    display: flex;
    gap: 10px;
    margin-top: 24px;
    padding-top: 24px;
    border-top: 1px solid var(--border);
    color: var(--muted-foreground);
  }
  .cup { display: grid; flex: none; align-self: start; padding-top: 2px; }
  .words { min-width: 0; }
  /* The button's words line up with the text above it. */
  .words :global(.coffee) { margin: 4px 0 4px -10px; }
  p { max-width: 65ch; margin: 0; font-size: var(--text-secondary); text-wrap: pretty; }
  .caption { font-size: var(--text-caption); }
  .error { color: var(--destructive); }

  @media (hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference) {
    .cup:hover :global(svg) { animation: cup-rise var(--duration) var(--ease-in-out); }
  }
  @keyframes cup-rise {
    50% { transform: translateY(-2px); }
  }

  @media (forced-colors: active) {
    .support { border-top-color: CanvasText; color: CanvasText; }
  }
</style>

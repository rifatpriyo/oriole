<script lang="ts">
  // The title bar's coffee button, the last of oriole's own, so a short line
  // stands between it and the window buttons. At rest it is only a cup: no
  // badge, no movement, and its card never opens by itself.
  import { support } from '$lib/cards.svelte';
  import { tooltip } from '$lib/nativeTooltip';
  import { isMac } from '$lib/platform';
  import CoffeeCup from './CoffeeCup.svelte';

  let { disabled = false, press }: { disabled?: boolean; press: () => void } = $props();

  let button: HTMLButtonElement;

  export function focus() {
    button.focus({ preventScroll: true });
  }
</script>

<button
  bind:this={button}
  type="button"
  {disabled}
  aria-label="Report a bug or support oriole"
  aria-haspopup="dialog"
  aria-expanded={support.open}
  aria-controls={support.open ? 'support-card' : undefined}
  use:tooltip={'Report a bug · Support oriole'}
  onclick={press}
>
  <CoffeeCup size={16} />
</button>
{#if !isMac}<span class="divider" aria-hidden="true"></span>{/if}

<style>
  button {
    display: grid;
    place-items: center;
    width: 46px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--caption-text);
    cursor: default;
    /* Colour only, even when pressed, as the caption buttons are. */
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      color var(--duration-fast) ease;
  }
  @media (hover: hover) and (pointer: fine) {
    button:hover { --steam: steam-drift; background: var(--accent); }
  }
  button[aria-expanded='true'] { background: var(--selected); }
  button:active { background: var(--selected); }
  button:focus-visible { outline: 2px solid var(--ring); outline-offset: -2px; }

  .divider {
    align-self: center;
    flex: none;
    width: 1px;
    height: 16px;
    margin-inline: 6px;
    background: var(--border);
  }

  @media (forced-colors: active) {
    button { color: ButtonText; }
    button:hover, button[aria-expanded='true'] { background: Highlight; color: HighlightText; forced-color-adjust: none; }
    .divider { background: CanvasText; }
  }
</style>

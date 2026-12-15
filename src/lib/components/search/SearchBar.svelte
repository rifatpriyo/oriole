<script lang="ts">
  // The search bar in the centre of the title bar. It only opens the command
  // palette, whose own field takes over. Without room it is just its icon,
  // because clicking it is the only way to the palette.
  import SearchIcon from '@lucide/svelte/icons/search';
  import { palette } from '$lib/cards.svelte';

  let { compact, disabled = false, press, open }: {
    /** There is no room for the whole bar. */
    compact: boolean;
    disabled?: boolean;
    /** The pointer went down on it, and the keyboard is still where it was. */
    press: () => void;
    open: (withKeyboard: boolean) => void;
  } = $props();
</script>

<button
  type="button"
  class="search"
  class:compact
  {disabled}
  aria-label="Search oriole"
  aria-haspopup="dialog"
  aria-expanded={palette.open}
  title="Search oriole"
  onpointerdown={press}
  onmousedown={(event) => event.preventDefault()}
  onclick={(event) => open(event.detail === 0)}
>
  <SearchIcon size={14} strokeWidth={2} aria-hidden="true" />
  {#if !compact}<span class="hint" aria-hidden="true">Search or jump to a service or action</span>{/if}
</button>

<style>
  .search {
    display: flex;
    align-self: center;
    align-items: center;
    gap: 8px;
    box-sizing: border-box;
    /* searchBarFits in titleBar.ts counts with this width. */
    width: clamp(240px, 34vw, 440px);
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--background);
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    cursor: default;
    /* Colour only, even when pressed, as the caption buttons are. */
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      color var(--duration-fast) ease;
  }
  .search.compact { justify-content: center; width: 28px; padding: 0; }
  .search > :global(svg) { flex: none; }
  .hint {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    transition: opacity var(--duration-fast) ease;
  }
  @media (hover: hover) and (pointer: fine) {
    .search:hover { border-color: var(--input); background: var(--accent); }
  }
  .search:active { background: var(--selected); }
  .search[aria-expanded='true'] { border-color: color-mix(in srgb, var(--primary) 40%, transparent); }
  .search[aria-expanded='true'] .hint { opacity: 0; }
  .search:focus-visible { outline: 2px solid var(--ring); outline-offset: 1px; }

  /* With the rest of the caption, it steps back while another app is in front. */
  :global(.titlebar[data-active='false']) .search > :global(*) { opacity: 0.7; }
  :global(.titlebar[data-active='false']) .search[aria-expanded='true'] .hint { opacity: 0; }

  @media (forced-colors: active) {
    .search { border-color: ButtonText; background: ButtonFace; color: ButtonText; }
    .search:hover, .search[aria-expanded='true'] { border-color: Highlight; }
  }
</style>

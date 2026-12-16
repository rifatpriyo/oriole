<script lang="ts">
  // Oriole's own title bar: the mark, the name and the open pane on the left, the
  // search bar in the centre of the window, and the Do not disturb countdown, the
  // update, history and coffee buttons and the window buttons on the right. The
  // rest of the bar drags the window, and a double-click maximises it, as a native
  // caption does. On a Mac the window buttons are macOS's own, at the left.
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';
  import { APP_NAME } from '$lib/brand';
  import { dial, palette, support } from '$lib/cards.svelte';
  import OrioleMark from '$lib/components/brand/OrioleMark.svelte';
  import DndCountdown from '$lib/components/dnd/DndCountdown.svelte';
  import HistoryButton from '$lib/components/history/HistoryButton.svelte';
  import SearchBar from '$lib/components/search/SearchBar.svelte';
  import SupportButton from '$lib/components/support/SupportButton.svelte';
  import UpdateButton from '$lib/components/updates/UpdateButton.svelte';
  import { lock } from '$lib/lock.svelte';
  import { isMac, titleBarDoubleClick } from '$lib/platform';
  import { searchBarFits } from '$lib/titleBar';
  import { updates } from '$lib/updates.svelte';
  import { windowActive } from '$lib/windowActive.svelte';

  let { pane, pressSearch, openSearch, openUpdate, openDnd, openSupport }: {
    pane: string | null;
    pressSearch: () => void;
    openSearch: (withKeyboard: boolean) => void;
    openUpdate: () => void;
    openDnd: () => void;
    openSupport: () => void;
  } = $props();

  // The buttons that open a card work while another one is open: it makes way. An
  // update that is being installed doesn't, and the rest wait until the card has gone.
  let resting = $derived(lock.phase !== 'open' || updates.underway);
  let covered = $derived(resting || updates.popup !== null || palette.busy || support.busy || dial.busy);

  let bar: HTMLElement;
  let name: HTMLElement;
  let controls: HTMLElement;
  let coffee: SupportButton | undefined = $state();
  /** There is no room for the whole search bar. */
  let compact = $state(false);

  // Asked only when something changes its width, such as the countdown appearing.
  onMount(() => {
    const observer = new ResizeObserver(() => {
      const { left, right } = bar.getBoundingClientRect();
      compact = !searchBarFits(
        right - left,
        name.getBoundingClientRect().right - left,
        right - controls.getBoundingClientRect().left,
      );
    });
    for (const part of [bar, name, controls]) observer.observe(part);
    return () => observer.disconnect();
  });

  export function focusSupport() {
    coffee?.focus();
  }

  const appWindow = getCurrentWindow();
  let maximized = $state(false);

  onMount(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    const sync = () => void appWindow.isMaximized().then((value) => (maximized = value)).catch(() => {});
    sync();
    void appWindow.onResized(sync).then((stop) => {
      if (disposed) stop();
      else unlisten = stop;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  /**
   * Tauri zooms the window on a double-click. On a Mac people can choose that it
   * minimises or does nothing instead, and then this answers first.
   */
  function doubleClick(event: MouseEvent) {
    if (!isMac || event.button !== 0 || event.detail !== 2) return;
    if (titleBarDoubleClick !== 'Minimize' && titleBarDoubleClick !== 'None') return;
    if (event.target instanceof Element && event.target.closest('button')) return;
    event.stopPropagation();
    if (event.type === 'mouseup' && titleBarDoubleClick === 'Minimize') void appWindow.minimize();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<header class="titlebar" class:mac={isMac} data-tauri-drag-region="deep" data-active={windowActive.current} bind:this={bar}
  onmousedown={doubleClick} onmouseup={doubleClick}>
  <div class="brand">
    <OrioleMark size={20} class="mark" />
    <span class="name" bind:this={name}>{APP_NAME}</span>
    {#if pane}
      <span class="divider" aria-hidden="true"></span>
      <span class="pane">{pane}</span>
    {/if}
  </div>

  {#if lock.shellVisible}
    <SearchBar {compact} disabled={resting} press={pressSearch} open={openSearch} />
  {/if}

  <div class="controls" bind:this={controls}>
    {#if lock.shellVisible}
      <DndCountdown disabled={resting} open={openDnd} />
      <UpdateButton disabled={resting || updates.popup !== null} open={openUpdate} />
      <HistoryButton disabled={covered} />
      <SupportButton bind:this={coffee} disabled={resting} press={openSupport} />
    {/if}
    {#if !isMac}
    <button type="button" aria-label="Minimise" title="Minimise" onclick={() => void appWindow.minimize()}>
      <span aria-hidden="true">&#xE921;</span>
    </button>
    <button
      type="button"
      aria-label={maximized ? 'Restore' : 'Maximise'}
      title={maximized ? 'Restore' : 'Maximise'}
      onclick={() => void appWindow.toggleMaximize()}
    >
      <span aria-hidden="true">{maximized ? '' : ''}</span>
    </button>
    <button type="button" class="close" aria-label="Close" title="Close" onclick={() => void appWindow.close()}>
      <span aria-hidden="true">&#xE8BB;</span>
    </button>
    {/if}
  </div>
</header>

<style>
  /* The sides share what is left, so the search bar stays in the window's centre
     until the buttons need more than half. */
  .titlebar {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(max-content, 1fr);
    align-items: stretch;
    height: var(--titlebar-height);
    background: var(--rail);
    border-bottom: 1px solid var(--border);
    user-select: none;
    -webkit-user-select: none;
    --caption-text: var(--foreground);
    --caption-mark: var(--primary);
  }
  /* In the background the caption dims, as Windows' own captions do. */
  .titlebar[data-active='false'] {
    --caption-text: var(--muted-foreground);
    --caption-mark: var(--muted-foreground);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
    overflow: hidden;
    /* Centres the mark over the rail below it. */
    padding-inline-start: calc((var(--rail-width) - 13px) / 2);
  }
  /* With the rail on another side there is nothing below to centre over. */
  :global(html:not([data-rail='left'])) .brand {
    padding-inline-start: 14px;
  }
  /* After the window buttons, which macOS draws over the bar. */
  .titlebar.mac .brand { padding-inline-start: var(--window-buttons); }
  .titlebar.mac .controls { padding-inline-end: 6px; }
  .brand :global(.mark) {
    color: var(--caption-mark);
    transition: color var(--duration-fast) ease;
  }
  .name {
    flex: none;
    color: var(--caption-text);
    transition: color var(--duration-fast) ease;
    font-family: var(--font-display);
    font-size: var(--text-body);
    font-weight: 600;
    letter-spacing: 0;
  }
  .divider {
    flex: none;
    width: 1px;
    height: 14px;
    margin-inline: 3px;
    background: var(--selected-border);
  }
  .pane {
    overflow: hidden;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .controls { display: flex; grid-column: 3; justify-self: end; }
  .controls button {
    display: grid;
    place-items: center;
    width: 46px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--caption-text);
    /* Windows' own caption glyphs, installed with Windows; nothing is downloaded. */
    font: 10px 'Segoe Fluent Icons', 'Segoe MDL2 Assets';
    cursor: default;
    /* Colour only, even when pressed, as Windows' own caption buttons are. */
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      color var(--duration-fast) ease;
  }
  @media (hover: hover) and (pointer: fine) {
    .controls button:hover { background: var(--accent); }
    .controls .close:hover { background: #c42b1c; color: #ffffff; }
  }
  .controls button:active { background: var(--selected); }
  .controls .close:active { background: #b22a1b; color: #ffffff; }
  .controls button:focus-visible { outline: 2px solid var(--ring); outline-offset: -2px; }

  @media (forced-colors: active) {
    .titlebar { border-bottom-color: CanvasText; }
    .brand :global(.mark) { color: CanvasText; }
    .controls button { color: ButtonText; }
    .controls button:hover, .controls .close:hover { background: Highlight; color: HighlightText; forced-color-adjust: none; }
  }
</style>

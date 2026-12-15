<script lang="ts">
  // The command palette: one field that goes to any service or account and runs
  // any action. What it lists and how it ranks is in palette.ts, and App.svelte
  // runs what is chosen. Rust has hidden the service page before this is drawn,
  // because a native page would cover it.
  import BellIcon from '@lucide/svelte/icons/bell';
  import BugIcon from '@lucide/svelte/icons/bug';
  import CircleArrowUpIcon from '@lucide/svelte/icons/circle-arrow-up';
  import ClockIcon from '@lucide/svelte/icons/clock';
  import CoffeeIcon from '@lucide/svelte/icons/coffee';
  import DownloadIcon from '@lucide/svelte/icons/download';
  import LockIcon from '@lucide/svelte/icons/lock';
  import MessagesSquareIcon from '@lucide/svelte/icons/messages-square';
  import MoonIcon from '@lucide/svelte/icons/moon';
  import PaletteIcon from '@lucide/svelte/icons/palette';
  import PlusIcon from '@lucide/svelte/icons/plus';
  import PowerIcon from '@lucide/svelte/icons/power';
  import RefreshIcon from '@lucide/svelte/icons/refresh-cw';
  import SearchIcon from '@lucide/svelte/icons/search';
  import SettingsIcon from '@lucide/svelte/icons/settings';
  import TextSearchIcon from '@lucide/svelte/icons/text-search';
  import TrashIcon from '@lucide/svelte/icons/trash-2';
  import { onMount, untrack } from 'svelte';
  import type { TransitionConfig } from 'svelte/transition';
  import { APP_NAME } from '$lib/brand';
  import { palette } from '$lib/cards.svelte';
  import OrioleMark from '$lib/components/brand/OrioleMark.svelte';
  import AccountChip from '$lib/components/shell/AccountChip.svelte';
  import Keycaps from '$lib/components/shell/Keycaps.svelte';
  import { lock } from '$lib/lock.svelte';
  import { EASE_IN_OUT, easeOut, reducedMotion } from '$lib/motion';
  import { keepSelection, labelParts, searchPalette, type PaletteGlyph, type PaletteItem } from '$lib/palette';
  import { serviceIcon } from '$lib/shell';

  let { items, choose, gone }: {
    /** Everything there is right now. It may change while the palette is open. */
    items: PaletteItem[];
    choose: (item: PaletteItem) => void;
    /** The card has faded out, so the service page may come back. */
    gone: () => void;
  } = $props();

  const ICONS: Record<PaletteGlyph, typeof MoonIcon> = {
    moon: MoonIcon, bell: BellIcon, clock: ClockIcon, search: TextSearchIcon, messages: MessagesSquareIcon, clear: TrashIcon,
    download: DownloadIcon, settings: SettingsIcon, lock: LockIcon, update: CircleArrowUpIcon, check: RefreshIcon,
    theme: PaletteIcon, add: PlusIcon, bug: BugIcon, coffee: CoffeeIcon, quit: PowerIcon,
  };
  /** The first rows arrive one after another. The rest are simply there. */
  const CASCADE = 8;
  const ENTRANCE = 320;
  const ROW = 44;

  let input: HTMLInputElement;
  let scroller: HTMLElement;
  let mark: HTMLElement | undefined = $state();

  let query = $state('');
  let entering = $state(true);
  let chosen = $state<string | null>(null);
  let selected = $state<string | null>(null);

  // What was chosen lately counts from the next time on, so nothing moves as it is chosen.
  const recent = untrack(() => palette.recent);
  let groups = $derived(searchPalette(items, query, recent));
  let ids = $derived(groups.flatMap(({ rows }) => rows.map(({ item }) => item.id)));
  let found = $derived(new Map(groups.flatMap(({ rows }) => rows.map(({ item }, index) => [item.id, { item, index }]))));
  // Unread counts come and go without this changing, so the list only moves for a row that does.
  let order = $derived(ids.join('\n'));
  /** The headings help to tell several kinds of rows apart. */
  let headed = $derived(query.trim() === '' || groups.length > 1);
  const optionId = (id: string) => `palette-${id}`;

  onMount(() => {
    input.focus({ preventScroll: true });
    const timer = setTimeout(() => (entering = false), ENTRANCE);
    return () => {
      clearTimeout(timer);
      clearTimeout(choosing);
    };
  });

  // A row that has gone hands the selection to the nearest one.
  let before: string[] = [];
  let height = 0;
  $effect.pre(() => {
    void order;
    void query;
    untrack(() => {
      height = scroller?.offsetHeight ?? 0;
      selected = keepSelection(ids, before, selected);
      before = ids;
    });
  });

  // The card grows and shrinks with its list instead of jumping.
  $effect(() => {
    void order;
    untrack(() => {
      const next = scroller.offsetHeight;
      if (!height || height === next || reducedMotion()) return;
      scroller.animate(
        [{ height: `${height}px`, overflow: 'hidden' }, { height: `${next}px`, overflow: 'hidden' }],
        { duration: 160, easing: EASE_IN_OUT },
      );
    });
  });

  /** Whether the highlight glides to its next row. While the list changes it is simply there. */
  let glides = false;
  let drawn: Animation | undefined;

  $effect(() => {
    void order;
    void headed;
    const id = selected;
    const from = mark;
    untrack(() => {
      const row = id && document.getElementById(optionId(id));
      if (!row || !from) return;
      const to = row.offsetTop;
      const still = !glides || !drawn || reducedMotion();
      const start = still ? to : new DOMMatrix(getComputedStyle(from).transform).m42;
      const next = from.animate(
        [{ transform: `translateY(${start}px)` }, { transform: `translateY(${to}px)` }],
        { duration: still ? 0 : 140, easing: EASE_IN_OUT, fill: 'both' },
      );
      drawn?.cancel();
      drawn = next;
      glides = false;
    });
  });

  function select(id: string | undefined, glide = true) {
    if (id === undefined || id === selected) return;
    glides = glide;
    selected = id;
  }

  /** With the keyboard, the row comes into view, and the first one brings the heading above it. */
  function go(index: number) {
    const id = ids[index];
    if (id === undefined) return;
    select(id);
    if (index === 0) scroller.scrollTop = 0;
    else document.getElementById(optionId(id))?.scrollIntoView({ block: 'nearest' });
  }

  /** Typing starts again at the best row. Both change together, so the list is drawn once. */
  function type(text: string) {
    query = text;
    selected = null;
    before = [];
    scroller.scrollTop = 0;
  }

  function keydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    // The field is the only stop in the card. Esc belongs to App.svelte.
    if (event.key === 'Tab') return event.preventDefault();
    if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) return;
    const at = selected === null ? -1 : ids.indexOf(selected);
    const last = ids.length - 1;
    const page = Math.max(1, Math.floor(scroller.clientHeight / ROW) - 1);
    const next = {
      ArrowDown: at === last ? 0 : at + 1,
      ArrowUp: at <= 0 ? last : at - 1,
      Home: 0,
      End: last,
      PageDown: Math.min(last, at + page),
      PageUp: Math.max(0, at - page),
    }[event.key];
    if (next !== undefined) {
      event.preventDefault();
      if (chosen === null) go(next);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      if (!event.repeat) run(selected);
    }
  }

  // A list that scrolls under a resting pointer sends moves too, from the same place.
  let pointer: { x: number; y: number } | undefined;
  function pointermove(event: PointerEvent, id: string) {
    const moved = pointer && (pointer.x !== event.clientX || pointer.y !== event.clientY);
    pointer = { x: event.clientX, y: event.clientY };
    if (moved && chosen === null) select(id);
  }

  let choosing: ReturnType<typeof setTimeout> | undefined;

  /** The row lights up for a moment, then the card leaves and the choice is carried out. */
  function run(id: string | null) {
    const item = id === null ? undefined : found.get(id)?.item;
    if (!item || chosen !== null) return;
    select(item.id, false);
    chosen = item.id;
    choosing = setTimeout(() => choose(item), 120);
  }

  // Spoken once the typing pauses.
  let spoken = $state('');
  $effect(() => {
    const { length } = ids;
    const next = length === 0 ? 'No matches' : length === 1 ? '1 result' : `${length} results`;
    const timer = setTimeout(() => (spoken = next), 300);
    return () => clearTimeout(timer);
  });

  /** A row that typing brings in fades in. The first ones have their own entrance. */
  function arrive(_: Element): TransitionConfig {
    return { duration: entering ? 0 : 120, easing: easeOut, css: (t) => `opacity: ${t};` };
  }

  // Locking takes the card away at once, so nothing is left over the lock screen.
  function clear(_: Element): TransitionConfig {
    return { duration: lock.phase === 'open' ? 160 : 0, easing: easeOut, css: (t) => `opacity: ${t};` };
  }

  function leave(_: Element): TransitionConfig {
    const still = reducedMotion();
    return {
      duration: lock.phase === 'open' ? 120 : 0,
      easing: easeOut,
      css: (t, u) => `opacity: ${t};${still ? '' : ` transform: scale(${1 - 0.01 * u});`}`,
    };
  }
</script>

<div class="layer">
  <!-- Esc does the same for the keyboard, which stays in the field until the card leaves. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="scrim" onpointerdown={() => palette.hide()} onmousedown={(event) => event.preventDefault()}
    out:clear onoutroend={gone}></div>

  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="card" class:entering role="dialog" aria-modal="true" aria-label="Search oriole" tabindex="-1" out:leave
    onmousedown={(event) => { if (event.target !== input) event.preventDefault(); }}>
    <div class="field">
      <SearchIcon size={18} strokeWidth={1.75} aria-hidden="true" />
      <input
        type="text"
        role="combobox"
        autocomplete="off"
        spellcheck="false"
        aria-label="Search oriole"
        aria-expanded={ids.length > 0}
        aria-controls="palette-list"
        aria-autocomplete="list"
        aria-activedescendant={selected === null ? undefined : optionId(selected)}
        placeholder="Jump to a service or run an action…"
        bind:this={input}
        value={query}
        oninput={(event) => type(event.currentTarget.value)}
        onkeydown={keydown}
      />
      <Keycaps keys={['Esc']} />
    </div>

    <div class="scroller" tabindex="-1" bind:this={scroller}>
      <div class="content">
        {#if ids.length}<div class="mark" class:chosen={chosen !== null} aria-hidden="true" bind:this={mark}></div>{/if}
        <div id="palette-list" role="listbox" aria-label="Results">
          {#each groups as { group, rows }, at (group)}
            {@const first = groups.slice(0, at).reduce((sum, { rows }) => sum + rows.length, 0)}
            <div role="group" aria-label={group}>
              {#if headed}<p class="heading" aria-hidden="true">{group}</p>{/if}
              {#each rows as { item, ranges }, index (item.id)}
                <!-- The keyboard stays in the field, which names the row it is on. -->
                <!-- svelte-ignore a11y_click_events_have_key_events -->
                <div
                  id={optionId(item.id)}
                  class="row"
                  role="option"
                  tabindex="-1"
                  aria-selected={item.id === selected}
                  data-step={first + index < CASCADE ? first + index : undefined}
                  onpointermove={(event) => pointermove(event, item.id)}
                  onclick={() => run(item.id)}
                  in:arrive|global
                >
                  <span class="icon" aria-hidden="true">
                    {#if typeof item.icon === 'string'}
                      {@const Icon = ICONS[item.icon]}
                      <Icon size={16} strokeWidth={2} />
                    {:else}
                      <img src={serviceIcon(item.icon.service)} alt="" width="16" height="16" />
                      {#if item.icon.chip}<AccountChip position={item.icon.chip} />{/if}
                    {/if}
                  </span>
                  <span class="label">
                    {#each labelParts(item.label, ranges) as { text, matched }, part (part)}<span class:matched>{text}</span>{/each}
                  </span>
                  {#if item.detail}<span class="detail">{item.detail}</span>{/if}
                  {#if item.keys}<Keycaps keys={item.keys} />{/if}
                </div>
              {/each}
            </div>
          {/each}
        </div>
        {#if !ids.length}
          <div class="none">
            <span class="glass" aria-hidden="true"><SearchIcon size={32} strokeWidth={1.5} /></span>
            <p class="lead">No matches for “{query.trim()}”</p>
            <p>Try a service name, or words like theme, mute or lock.</p>
          </div>
        {/if}
      </div>
    </div>

    <footer aria-hidden="true">
      <span>↑↓ to move · Enter to open · Esc to close</span>
      <span class="name"><OrioleMark size={12} /> {APP_NAME}</span>
    </footer>
    <p class="sr-only" aria-live="polite">{spoken}</p>
  </div>
</div>

<style>
  .layer { --top: clamp(16px, 12%, 96px); position: absolute; inset: 0; z-index: 1; overflow: hidden; }
  .scrim {
    position: absolute;
    inset: 0;
    background: color-mix(in srgb, var(--background) 55%, transparent);
    animation: appear var(--duration) var(--ease-out);
  }

  /* It hangs under the search bar, in the centre of the window. */
  .card {
    position: absolute;
    top: var(--top);
    inset-inline: 0;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    width: min(640px, calc(100% - 32px));
    max-height: calc(100% - var(--top) - 16px);
    margin-inline: auto;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--popover);
    color: var(--popover-foreground);
    transform-origin: center top;
    animation: card-in 200ms var(--ease-out);
  }
  .card:focus { outline: none; }
  /* The same quiet lit edge as the update popup's. */
  .card::before {
    content: '';
    position: absolute;
    top: 0;
    inset-inline: 24px;
    height: 1px;
    background: color-mix(in srgb, var(--primary) 18%, transparent);
  }

  .field {
    display: flex;
    flex: none;
    align-items: center;
    gap: 12px;
    height: 56px;
    padding-inline: 18px 16px;
    border-bottom: 1px solid var(--border);
    color: var(--muted-foreground);
  }
  .field > :global(svg) { flex: none; }
  input {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--foreground);
    font: inherit;
    font-size: var(--text-heading);
    text-overflow: ellipsis;
  }
  /* The caret says where the keyboard is. The card holds nothing else to focus. */
  input:focus-visible { outline: none; }
  input::placeholder { color: var(--muted-foreground); opacity: 1; }

  .scroller {
    flex: 0 1 auto;
    min-height: 0;
    overflow: hidden auto;
    scrollbar-width: thin;
    scrollbar-color: var(--input) transparent;
  }
  .scroller:focus { outline: none; }
  .content { position: relative; padding: 8px; }
  .heading {
    display: flex;
    align-items: center;
    height: 28px;
    margin: 0;
    padding-inline: 10px;
    color: var(--muted-foreground);
    font-size: var(--text-caption);
    letter-spacing: 0.04em;
  }

  /* One highlight for all rows. It moves between them. */
  .mark {
    position: absolute;
    top: 0;
    inset-inline: 8px;
    box-sizing: border-box;
    height: 44px;
    border: 1px solid var(--selected-border);
    border-radius: var(--radius);
    background: var(--selected);
  }
  .mark::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: color-mix(in srgb, var(--primary) 10%, transparent);
    opacity: 0;
    transition: opacity var(--duration-fast) var(--ease-out);
  }
  .mark.chosen::after { opacity: 1; }

  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 44px;
    padding-inline: 8px 10px;
    border-radius: var(--radius);
    cursor: default;
    scroll-margin-block: 8px;
  }
  .icon {
    --chip-surface: var(--accent);
    position: relative;
    display: grid;
    flex: none;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 8px;
    background: var(--accent);
    color: var(--foreground);
  }
  .icon img { display: block; }
  .label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-size: var(--text-body);
    text-overflow: ellipsis;
    white-space: pre;
  }
  .matched { color: var(--foreground); font-weight: 600; }
  .detail {
    flex: none;
    max-width: 45%;
    overflow: hidden;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    font-variant-numeric: tabular-nums;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .none {
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 6px;
    min-height: 200px;
    padding: 16px 24px;
    text-align: center;
  }
  .none p { max-width: 100%; margin: 0; color: var(--muted-foreground); font-size: var(--text-secondary); text-wrap: pretty; }
  .none .lead { overflow: hidden; color: var(--foreground); font-size: var(--text-body); font-weight: 500; text-overflow: ellipsis; }
  .glass {
    display: grid;
    place-items: center;
    width: 64px;
    height: 64px;
    margin-bottom: 6px;
    border-radius: 50%;
    background: var(--secondary);
    color: var(--muted-foreground);
  }

  footer {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    height: 32px;
    padding-inline: 16px;
    border-top: 1px solid var(--border);
    color: var(--muted-foreground);
    font-size: var(--text-caption);
    white-space: nowrap;
  }
  .name { display: flex; align-items: center; gap: 6px; }

  .entering .mark { animation: appear var(--duration-fast) var(--ease-out) 160ms backwards; }
  .entering .row[data-step] { animation: rise var(--duration) var(--ease-out) backwards; }
  .entering .row[data-step='1'] { animation-delay: 16ms; }
  .entering .row[data-step='2'] { animation-delay: 32ms; }
  .entering .row[data-step='3'] { animation-delay: 48ms; }
  .entering .row[data-step='4'] { animation-delay: 64ms; }
  .entering .row[data-step='5'] { animation-delay: 80ms; }
  .entering .row[data-step='6'] { animation-delay: 96ms; }
  .entering .row[data-step='7'] { animation-delay: 112ms; }

  @keyframes appear {
    from { opacity: 0; }
  }
  @keyframes card-in {
    from { opacity: 0; transform: translateY(-6px) scale(0.98); }
  }
  @keyframes rise {
    from { opacity: 0; transform: translateY(4px); }
  }
  @media (prefers-reduced-motion: reduce) {
    .card, .entering .row[data-step] { animation-name: appear; animation-delay: 0s; }
  }

  @media (forced-colors: active) {
    .scrim { background: Canvas; }
    .card { border-color: CanvasText; background: Canvas; color: CanvasText; }
    .card::before { background: transparent; }
    .field, .heading, .detail, footer, .none p, .glass { color: CanvasText; }
    .field { border-bottom-color: CanvasText; }
    footer { border-top-color: CanvasText; }
    .mark { border-color: Highlight; background: Highlight; forced-color-adjust: none; }
    .row[aria-selected='true'] { color: HighlightText; forced-color-adjust: none; }
    .row[aria-selected='true'] .detail { color: HighlightText; }
    .icon, .glass { background: Canvas; color: CanvasText; }
    .matched { color: inherit; font-weight: inherit; text-decoration: underline; }
  }
</style>

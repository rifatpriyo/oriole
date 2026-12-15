<script lang="ts">
  // The notification history: a panel beside the open service's page. It takes
  // its width from the content area, because nothing here can float over a
  // native page. In a narrow window it covers the area, and Rust hides the page.
  import MessagesSquareIcon from '@lucide/svelte/icons/messages-square';
  import XIcon from '@lucide/svelte/icons/x';
  import { onMount, tick } from 'svelte';
  import { flip } from 'svelte/animate';
  import { fade, type TransitionConfig } from 'svelte/transition';
  import { APP_NAME } from '$lib/brand';
  import { Button } from '$lib/components/ui/button';
  import { historyLines } from '$lib/history';
  import { history } from '$lib/history.svelte';
  import { EASE_IN_OUT, easeInOut, easeOut, play, reducedMotion } from '$lib/motion';
  import { serviceIcon, type Service, type ServiceId } from '$lib/shell';
  import HistoryRow from './HistoryRow.svelte';

  let { services, covering, openEntry }: {
    /** In the rail's order. */
    services: Service[];
    /** There is no room beside the page, so the panel fills the area. */
    covering: boolean;
    openEntry: (id: number) => void;
  } = $props();

  /** The first rows arrive one after another. The rest are simply there. */
  const CASCADE = 8;
  const ENTRANCE = 440;
  /** How many rows leave one after another when the list is cleared. */
  const LEAVING = 12;
  const LEAVE_STEP = 20;
  const LEAVE = 180;
  /** How many of them there were when Clear was pressed. */
  let leaving = $state(0);

  let scroller: HTMLElement;
  let pills: HTMLElement | undefined = $state();
  let closeButton: HTMLElement | null = $state(null);
  let cancelButton: HTMLElement | null = $state(null);

  let now = $state(Date.now());
  let entering = $state(true);
  let confirming = $state(false);
  let clearing = $state(false);
  let chosen = $state<number | null>(null);
  let filter = $state<ServiceId | null>(null);
  /** The row that Tab reaches. */
  let current = $state<number | null>(null);

  let accounts = $derived(new Map(services.map((service) => [service.id, service])));
  let sources = $derived(services.filter((service) => history.entries.some((entry) => entry.serviceId === service.id)));
  // A filter whose last entry has gone goes back to All.
  let shownFilter = $derived(sources.length > 1 && sources.some((service) => service.id === filter) ? filter : null);
  let shown = $derived(shownFilter ? history.entries.filter((entry) => entry.serviceId === shownFilter) : history.entries);
  // Only a new day moves the headings. The list is compared again whenever this
  // changes, which would cut short a row that is still moving.
  let day = $derived(new Date(now).setHours(0, 0, 0, 0));
  let lines = $derived(historyLines(shown, day));
  let tabbable = $derived(shown.some((entry) => entry.id === current) ? current : (shown[0]?.id ?? null));

  onMount(() => {
    const first = shown[0];
    if (first) focusRow(first.id);
    else closeButton?.focus();
    const entered = setTimeout(() => (entering = false), ENTRANCE);
    const clock = setInterval(() => (now = Date.now()), 30_000);
    return () => {
      clearTimeout(entered);
      clearInterval(clock);
    };
  });

  // A new entry is measured from now, not from the last tick of the clock.
  $effect(() => {
    void history.entries;
    now = Date.now();
  });

  function focusRow(id: number) {
    current = id;
    scroller.querySelector<HTMLElement>(`[data-entry="${id}"]`)?.focus();
  }

  function dismiss(id: number) {
    const index = shown.findIndex((entry) => entry.id === id);
    const next = shown[index + 1] ?? shown[index - 1];
    if (next) focusRow(next.id);
    else closeButton?.focus();
    void history.dismiss(id);
  }

  /** Shows the choice for a moment, then opens the service. */
  function open(id: number) {
    if (chosen !== null) return;
    chosen = id;
    setTimeout(() => {
      chosen = null;
      openEntry(id);
    }, 120);
  }

  async function askToClear() {
    confirming = true;
    await tick();
    cancelButton?.focus();
  }

  async function stopAsking() {
    confirming = false;
    await tick();
    closeButton?.focus();
  }

  async function clear() {
    clearing = true;
    leaving = Math.min(lines.length, LEAVING);
    await history.clear();
    await stopAsking();
    setTimeout(() => (clearing = false), leaving * LEAVE_STEP + LEAVE);
  }

  /** The tint slides from the pill it was on to the new one. */
  async function choose(id: ServiceId | null) {
    const mark = () => pills?.querySelector('.mark') ?? undefined;
    const from = mark()?.getBoundingClientRect();
    filter = id;
    scroller.scrollTop = 0;
    await tick();
    const moved = mark();
    moved?.parentElement?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    const to = moved?.getBoundingClientRect();
    if (!from || !to || from.left === to.left) return;
    play(moved, [
      { transform: `translateX(${from.left - to.left}px) scaleX(${from.width / to.width})`, transformOrigin: '0 50%' },
      { transform: 'none', transformOrigin: '0 50%' },
    ], 220, EASE_IN_OUT);
  }

  function keydown(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      if (confirming) void stopAsking();
      else history.close(true);
      return;
    }
    if (!(event.target instanceof Element) || !scroller.contains(event.target)) return;
    const index = shown.findIndex((entry) => entry.id === tabbable);
    if (index < 0) return;
    const moves: Partial<Record<string, number>> = {
      ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: shown.length - 1,
    };
    const to = moves[event.key];
    if (to !== undefined) {
      event.preventDefault();
      focusRow(shown[Math.min(shown.length - 1, Math.max(0, to))].id);
    } else if (event.key === 'Delete') {
      event.preventDefault();
      if (!event.repeat) dismiss(shown[index].id);
    }
  }

  /** A new row opens from its top edge while the ones below glide down to make room. */
  function arrive(_: Element): TransitionConfig {
    const still = reducedMotion();
    return {
      duration: 220,
      css: (t) => `opacity: ${easeOut(t)};${still ? '' : ` clip-path: inset(0 0 ${100 - 100 * easeInOut(t)}% 0);`}`,
    };
  }

  /** A dismissed row slides out to the right. A cleared list leaves from the bottom up. */
  function leave(node: Element, { index }: { index: number }): TransitionConfig {
    const last = leaving - 1;
    if (clearing && index > last) return { duration: 0 };
    const still = reducedMotion();
    // Svelte holds a leaving row in its place with a transform of its own.
    const held = getComputedStyle(node).transform;
    const place = held === 'none' ? '' : held;
    return {
      duration: LEAVE,
      delay: clearing && !still ? (last - index) * LEAVE_STEP : 0,
      easing: easeOut,
      css: (t, u) => `opacity: ${t};${still ? '' : ` transform: ${place} translateX(${u * 24}px);`}`,
    };
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  id="history-panel"
  class="panel"
  class:covering
  class:entering
  role="dialog"
  aria-label="Notification history"
  tabindex="-1"
  onkeydown={keydown}
>
  <div class="contents" out:fade={{ duration: 120, easing: easeOut }}>
    <header>
      <h2>Notifications</h2>
      {#if confirming}
        <span class="ask">Clear all {history.entries.length}?</span>
        <div class="actions">
          <Button variant="secondary" size="xs" disabled={clearing} onclick={clear}>Clear</Button>
          <Button variant="ghost" size="xs" bind:ref={cancelButton} onclick={stopAsking}>Cancel</Button>
        </div>
      {:else}
        {#if history.entries.length}<span class="count">{history.entries.length}</span>{/if}
        <div class="actions">
          {#if history.entries.length}
            <Button variant="ghost" size="sm" onclick={askToClear}>Clear all</Button>
          {/if}
          <Button variant="ghost" size="icon-sm" aria-label="Close, Esc" bind:ref={closeButton} onclick={() => history.close(true)}>
            <XIcon aria-hidden="true" />
          </Button>
        </div>
      {/if}
    </header>

    {#if history.error}<p class="error" role="alert">{history.error}</p>{/if}

    {#if sources.length > 1}
      <div class="pills" role="group" aria-label="Show notifications from" bind:this={pills}>
        <button type="button" class="pill" aria-pressed={shownFilter === null} onclick={() => choose(null)}>
          {#if shownFilter === null}<span class="mark"></span>{/if}
          <span class="label">All</span>
        </button>
        {#each sources as service (service.id)}
          <button type="button" class="pill" aria-pressed={shownFilter === service.id} onclick={() => choose(service.id)}>
            {#if shownFilter === service.id}<span class="mark"></span>{/if}
            <span class="label"><img src={serviceIcon(service.id)} width="14" height="14" alt="" />{service.name}</span>
          </button>
        {/each}
      </div>
    {/if}

    <div class="scroller" bind:this={scroller}>
      {#key shownFilter}
        <ul in:fade={{ duration: 120 }} out:fade={{ duration: 120 }}>
          {#each lines as line, index (line.key)}
            <li
              data-step={entering && index < CASCADE ? index : undefined}
              in:arrive
              out:leave={{ index }}
              animate:flip={{
                duration: reducedMotion() ? 0 : 220,
                delay: history.change === 'shrank' && !reducedMotion() ? 140 : 0,
                easing: easeInOut,
              }}
            >
              {#if line.entry}
                {@const entry = line.entry}
                <HistoryRow
                  {entry}
                  name={accounts.get(entry.serviceId)?.name ?? ''}
                  account={accounts.get(entry.serviceId)?.account}
                  {now}
                  live={!entering}
                  tabbable={entry.id === tabbable}
                  chosen={entry.id === chosen}
                  open={() => open(entry.id)}
                  dismiss={() => dismiss(entry.id)}
                  focused={() => (current = entry.id)}
                />
              {:else}
                <h3>{line.heading}</h3>
              {/if}
            </li>
          {/each}
        </ul>
      {/key}
      {#if !history.entries.length}
        <div class="empty" in:fade={{ duration: 160, delay: clearing ? leaving * LEAVE_STEP : LEAVE }}>
          <span class="glyph"><MessagesSquareIcon size={40} strokeWidth={1.5} aria-hidden="true" /></span>
          <p class="lead">No notifications yet</p>
          <p>New messages from your services show up here while {APP_NAME} is running.</p>
        </div>
      {/if}
    </div>

    <footer>Last 50 notifications. They're cleared when you quit {APP_NAME}.</footer>
  </div>
</div>

<style>
  .panel {
    position: relative;
    display: grid;
    grid-area: 1 / 2 / 3 / 3;
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    width: 360px;
    min-height: 0;
    overflow: hidden;
    background: var(--card);
  }
  .panel.covering {
    position: absolute;
    inset: 0;
    z-index: 1;
    grid-area: auto;
    width: auto;
  }
  .panel:focus-visible { outline: none; }
  /* The edge facing the page. */
  .panel::before {
    content: '';
    position: absolute;
    z-index: 1;
    inset-block: 0;
    left: 0;
    width: 1px;
    background: var(--border);
  }
  .panel.entering::before {
    transform-origin: 50% 0;
    animation: edge-draw 280ms var(--ease-in-out);
  }
  .contents { display: flex; flex-direction: column; min-width: 0; min-height: 0; }

  header {
    display: flex;
    flex: none;
    align-items: center;
    gap: 8px;
    height: 48px;
    padding-inline: 16px 8px;
  }
  h2 {
    margin: 0;
    font-size: var(--text-heading);
    font-weight: 600;
    line-height: 1.2;
  }
  .count, .ask { color: var(--muted-foreground); font-size: var(--text-secondary); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .ask { color: var(--foreground); }
  .actions { display: flex; flex: none; align-items: center; gap: 4px; margin-inline-start: auto; }
  .error { flex: none; margin: 0; padding: 0 16px 8px; color: var(--destructive); font-size: var(--text-secondary); }

  .pills {
    display: flex;
    flex: none;
    gap: 4px;
    padding: 2px 16px 8px;
    overflow: auto hidden;
    scrollbar-width: none;
  }
  .pill {
    position: relative;
    flex: none;
    height: 28px;
    padding: 0 10px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: var(--muted-foreground);
    font: inherit;
    font-size: var(--text-caption);
    cursor: default;
    transition: background-color var(--duration-fast) ease, color var(--duration-fast) ease;
  }
  .pill[aria-pressed='true'] { color: var(--primary); }
  .pill:focus-visible { outline: 2px solid var(--ring); outline-offset: -2px; }
  @media (hover: hover) and (pointer: fine) {
    .pill:not([aria-pressed='true']):hover { background: var(--accent); color: var(--foreground); }
  }
  .label { position: relative; display: flex; align-items: center; gap: 6px; white-space: nowrap; }
  .mark {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: color-mix(in srgb, var(--primary) 12%, transparent);
  }

  .scroller {
    display: grid;
    flex: 1;
    align-content: start;
    min-height: 0;
    overflow: hidden auto;
    scrollbar-width: thin;
    scrollbar-color: var(--input) transparent;
  }
  ul {
    position: relative;
    grid-area: 1 / 1;
    min-width: 0;
    margin: 0;
    padding: 0 8px 8px;
    list-style: none;
  }
  h3 {
    margin: 0;
    padding: 10px 12px 4px;
    color: var(--muted-foreground);
    font-size: var(--text-caption);
    font-weight: 500;
    line-height: 1.2;
  }

  .empty {
    display: grid;
    grid-area: 1 / 1;
    align-content: center;
    justify-items: center;
    gap: 6px;
    min-height: 260px;
    padding: 24px 32px;
    text-align: center;
  }
  .glyph {
    display: grid;
    place-items: center;
    width: 80px;
    height: 80px;
    margin-bottom: 8px;
    border-radius: 50%;
    background: var(--secondary);
    color: var(--muted-foreground);
  }
  .empty p { margin: 0; color: var(--muted-foreground); font-size: var(--text-secondary); text-wrap: pretty; }
  .empty .lead { color: var(--foreground); font-size: var(--text-body); font-weight: 500; }

  footer {
    flex: none;
    padding: 10px 16px;
    border-top: 1px solid var(--border);
    color: var(--muted-foreground);
    font-size: var(--text-caption);
  }

  /* Opening: the header settles, then the first rows follow. */
  .entering header, .entering .pills { animation: panel-in var(--duration) var(--ease-out); --from: 6px; }
  .entering .empty, .entering footer { animation: panel-fade var(--duration) var(--ease-out) backwards 80ms; }
  li[data-step] { animation: panel-in 200ms var(--ease-out) backwards; --from: 12px; }
  li[data-step='1'] { animation-delay: 28ms; }
  li[data-step='2'] { animation-delay: 56ms; }
  li[data-step='3'] { animation-delay: 84ms; }
  li[data-step='4'] { animation-delay: 112ms; }
  li[data-step='5'] { animation-delay: 140ms; }
  li[data-step='6'] { animation-delay: 168ms; }
  li[data-step='7'] { animation-delay: 196ms; }
  @keyframes panel-in {
    from { opacity: 0; transform: translateX(var(--from)); }
  }
  @keyframes panel-fade {
    from { opacity: 0; }
  }
  @keyframes edge-draw {
    from { transform: scaleY(0); }
  }
  @media (prefers-reduced-motion: reduce) {
    .panel.entering::before { animation: none; }
    .entering header, .entering .pills, li[data-step] { animation-name: panel-fade; animation-delay: 0s; }
  }

  @media (forced-colors: active) {
    .panel { background: Canvas; color: CanvasText; }
    .panel::before { background: CanvasText; }
    footer { border-top-color: CanvasText; }
    h3, footer, .count, .empty p, .error, .glyph { color: CanvasText; }
    .glyph { background: Canvas; }
    .pill { color: ButtonText; }
    .pill[aria-pressed='true'] { color: HighlightText; forced-color-adjust: none; }
    .mark { background: Highlight; }
  }
</style>

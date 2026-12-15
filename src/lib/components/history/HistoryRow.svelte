<script lang="ts">
  // One notification: the service, who wrote and when, and the start of the message.
  import BellOffIcon from '@lucide/svelte/icons/bell-off';
  import MoonIcon from '@lucide/svelte/icons/moon';
  import XIcon from '@lucide/svelte/icons/x';
  import { untrack } from 'svelte';
  import { fullTime, genericBody, silencedText, timeLabel, type HistoryEntry } from '$lib/history';
  import { tooltip } from '$lib/nativeTooltip';
  import AccountChip from '$lib/components/shell/AccountChip.svelte';
  import { serviceIcon, type Account } from '$lib/shell';

  let { entry, name, account, now, live, tabbable, chosen, open, dismiss, focused }: {
    entry: HistoryEntry;
    /** What its account is called. */
    name: string;
    account?: Account;
    now: number;
    /** The panel was already open, so a new entry may draw attention to its dot. */
    live: boolean;
    /** Only one row is in the Tab order. The arrow keys reach the others. */
    tabbable: boolean;
    /** It was just chosen, and is about to open. */
    chosen: boolean;
    open: () => void;
    dismiss: () => void;
    focused: () => void;
  } = $props();

  const arriving = untrack(() => live && Date.now() - entry.at < 1500);

  let title = $derived(entry.title ?? name);
  let body = $derived(entry.body ?? genericBody(entry.serviceId));
  let quiet = $derived(silencedText(entry.silenced, name));
</script>

<div class="row" class:chosen onfocusin={focused}>
  <button type="button" class="open" data-entry={entry.id} tabindex={tabbable ? 0 : -1} onclick={open}>
    <span class="service">
      <img src={serviceIcon(entry.serviceId)} width="24" height="24" alt={entry.title ? name : ''} />
      {#if account && account.count > 1}<AccountChip position={account.position} />{/if}
      {#if !entry.read}<span class="dot" class:arriving></span><span class="sr-only">Unread</span>{/if}
    </span>
    <span class="text">
      <span class="first">
        <span class="title">{title}</span>
        <time datetime={new Date(entry.at).toISOString()} title={fullTime(entry.at)}>{timeLabel(entry.at, now)}</time>
        {#if quiet}
          <span class="quiet" use:tooltip={quiet}>
            {#if entry.silenced === 'dnd'}
              <MoonIcon size={12} strokeWidth={2} aria-hidden="true" />
            {:else}
              <BellOffIcon size={12} strokeWidth={2} aria-hidden="true" />
            {/if}
            <span class="sr-only">{quiet}</span>
          </span>
        {/if}
      </span>
      <span class="body">{body}</span>
    </span>
  </button>
  <button type="button" class="dismiss" aria-label="Dismiss" tabindex={tabbable ? 0 : -1} onclick={dismiss}>
    <XIcon size={14} strokeWidth={2} aria-hidden="true" />
  </button>
</div>

<style>
  .row {
    position: relative;
    border-radius: var(--radius);
    transition: background-color var(--duration-fast) ease;
  }
  @media (hover: hover) and (pointer: fine) {
    .row:hover { background: var(--accent); }
  }
  .row.chosen { background: color-mix(in srgb, var(--primary) 10%, transparent); }

  .open {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    width: 100%;
    min-height: 56px;
    padding: 12px;
    border: 0;
    border-radius: inherit;
    background: transparent;
    color: var(--foreground);
    font: inherit;
    text-align: start;
    cursor: default;
  }
  .open:focus-visible { outline: 2px solid var(--ring); outline-offset: -2px; }

  .service {
    --chip-surface: var(--card);
    position: relative;
    display: grid;
    flex: none;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 10px;
    background: var(--secondary);
  }
  .dot {
    position: absolute;
    top: -2px;
    left: -2px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--primary);
    box-shadow: 0 0 0 2px var(--card);
  }

  .text { display: grid; flex: 1; gap: 1px; min-width: 0; }
  .first { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-size: var(--text-body);
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  time {
    flex: none;
    color: var(--muted-foreground);
    font-size: var(--text-caption);
    font-variant-numeric: tabular-nums;
  }
  .quiet { display: grid; flex: none; color: var(--muted-foreground); }
  .body {
    display: -webkit-box;
    /* Room for the dismiss button, so it never covers a word. */
    padding-inline-end: 28px;
    overflow: hidden;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    line-height: 1.4;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .dismiss {
    position: absolute;
    right: 8px;
    bottom: 8px;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--muted-foreground);
    cursor: default;
    opacity: 0;
    transition: opacity var(--duration-fast) var(--ease-out), background-color var(--duration-fast) ease;
  }
  .row:focus-within .dismiss { opacity: 1; }
  @media (hover: hover) and (pointer: fine) {
    .row:hover .dismiss { opacity: 1; }
    .dismiss:hover { background: var(--selected); color: var(--foreground); }
  }
  /* There is no hover on a touch screen, so it is always there. */
  @media (hover: none) {
    .dismiss { opacity: 1; }
  }
  .dismiss:focus-visible { outline: 2px solid var(--ring); outline-offset: -1px; }

  @media (prefers-reduced-motion: no-preference) {
    .dot.arriving { animation: dot-pop 260ms var(--ease-out) 120ms backwards; }
  }
  @keyframes dot-pop {
    from { opacity: 0; transform: scale(0.6); }
    60% { opacity: 1; transform: scale(1.3); }
    to { transform: none; }
  }

  @media (forced-colors: active) {
    .open, .title, time, .body, .quiet { color: CanvasText; }
    .row { background: Canvas; }
    .row:hover, .row.chosen { outline: 1px solid Highlight; outline-offset: -1px; }
    .dismiss { color: ButtonText; }
    .dot { background: Highlight; forced-color-adjust: none; }
  }
</style>

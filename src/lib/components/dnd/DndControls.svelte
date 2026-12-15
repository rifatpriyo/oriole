<script lang="ts">
  // The dial with everything around it: the quick lengths, the two ends without
  // a number, and the buttons that turn Do not disturb on, change it and turn it
  // off. The card (DndCard.svelte) and Settings both show this.
  import { invoke } from '@tauri-apps/api/core';
  import { Button } from '$lib/components/ui/button';
  import { dndUntil, type DndState } from '$lib/dnd';
  import { dnd } from '$lib/dnd.svelte';
  import { lengthText, LONGEST, STEPS } from '$lib/dndDial';
  import DndDial from './DndDial.svelte';

  let { size = 216, enter = false, visible = true, done }: {
    size?: 216 | 176;
    /** Draw the dial when it appears. */
    enter?: boolean;
    /** Settings stays mounted while it is closed. */
    visible?: boolean;
    /** Something was chosen, and the card may leave. Settings stays. */
    done?: () => void;
  } = $props();

  const QUICK = [30, 60, 120, 480];

  let dial: DndDial;
  // What was there when something was chosen, so that a card on its way out doesn't change.
  let kept = $state.raw<DndState | null>(null);
  let current = $derived(kept ?? dnd.current);
  /** The length someone turned the dial to. Null: it shows the time left, or the last length when off. */
  let picked = $state<number | null>(null);
  let busy = $state(false);
  let error = $state('');

  let left = $derived(current.on && current.until !== null ? Math.max(0, (current.until - dnd.now) / 60_000) : null);
  let live = $derived(current.on && picked === null);
  let endless = $derived(live && current.until === null);
  let minutes = $derived(picked ?? left ?? current.lastMinutes);

  // It was turned on, changed or extended, here or in a menu: the dial counts down again.
  let running = $derived(current.on ? `${current.startedAt} ${current.until}` : '');
  $effect(() => {
    if (running) picked = null;
  });

  // Every length's end as Windows writes it, asked for once a minute, so turning
  // the dial never waits for an answer.
  let ends = $state.raw<Record<number, string>>({});
  let until = $derived(live ? dndUntil(current) : ends[minutes] ? `until ${ends[minutes]}` : '');
  $effect(() => {
    if (!visible) return;
    let timer: ReturnType<typeof setTimeout>;
    let gone = false;
    const ask = async () => {
      const now = Date.now();
      timer = setTimeout(ask, 60_000 - (now % 60_000) + 20);
      try {
        const labels = await invoke<string[]>('clock_labels', { times: STEPS.map((step) => now + step * 60_000) });
        if (!gone) ends = Object.fromEntries(STEPS.map((step, index) => [step, labels[index]]));
      } catch (cause) {
        console.error('Could not read the time:', cause);
      }
    };
    void ask();
    return () => {
      gone = true;
      clearTimeout(timer);
    };
  });

  export function focus() {
    dial.focus();
  }

  /** Something that ends the choosing. The card leaves once Rust has saved it. */
  async function choose(change: () => Promise<void>, turningOn = true) {
    if (busy) return;
    busy = true;
    error = '';
    if (done) kept = $state.snapshot(dnd.current);
    try {
      await change();
      if (turningOn) dial.flash();
      done?.();
    } catch (cause) {
      kept = null;
      error = String(cause);
    } finally {
      busy = false;
    }
  }

  /** More time changes the dial in place, so it can be pressed twice. */
  async function extend(by: 15 | 60) {
    error = '';
    try {
      await dnd.extend(by);
    } catch (cause) {
      error = String(cause);
    }
  }
</script>

<div class="controls" class:compact={size === 176}>
  <DndDial bind:this={dial} {minutes} {endless} {live} {until} {size} {enter} pick={(length) => (picked = length)} />

  <div class="options">
    <div class="chips" role="group" aria-label={live && left !== null ? 'Add time' : 'Quick lengths'}>
      {#if live && left !== null}
        <Button variant="secondary" size="sm" class="chip" aria-label="Add 15 minutes" disabled={left >= LONGEST} onclick={() => extend(15)}>+15 min</Button>
        <Button variant="secondary" size="sm" class="chip" aria-label="Add 1 hour" disabled={left >= LONGEST} onclick={() => extend(60)}>+1 h</Button>
      {:else}
        {#each QUICK as length (length)}
          <Button variant="secondary" size="sm" class="chip" onclick={() => dial.turnTo(length)}>{lengthText(length)}</Button>
        {/each}
      {/if}
    </div>

    <div class="ends">
      <Button variant="ghost" size="xs" onclick={() => choose(() => dnd.turnOn('morning'))}>Until tomorrow morning</Button>
      <Button variant="ghost" size="xs" onclick={() => choose(() => dnd.turnOn(null))}>Until I turn it off</Button>
    </div>

    <div class="actions">
      {#if !current.on || picked !== null}
        <Button class="main" onclick={() => choose(() => dnd.turnOn(minutes))}>
          {current.on ? 'Update to' : 'Turn on for'} {lengthText(minutes)}
        </Button>
      {/if}
      {#if current.on}
        <Button variant="secondary" class={live ? 'main' : undefined} onclick={() => choose(() => dnd.turnOff(), false)}>Turn off</Button>
      {/if}
    </div>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </div>
</div>

<style>
  .controls { display: grid; justify-items: center; gap: 16px; }
  .options { display: grid; gap: 12px; width: 100%; min-width: 0; }
  .chips, .actions { display: flex; gap: 8px; }
  .chips :global(.chip), .actions :global(.main) { flex: 1; font-variant-numeric: tabular-nums; }
  .chips :global(.chip) { padding-inline: 4px; }
  .ends {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px;
    color: var(--muted-foreground);
  }
  .error { margin: 0; color: var(--destructive); font-size: var(--text-secondary); text-align: center; text-wrap: pretty; }

  .compact { grid-template-columns: auto minmax(0, 320px); align-items: center; justify-content: center; gap: 28px; }

  @media (max-width: 679px) {
    .compact { grid-template-columns: minmax(0, 320px); gap: 16px; }
  }
  @media (forced-colors: active) {
    .ends, .error { color: CanvasText; }
  }
</style>

<script lang="ts">
  // Change PIN, inside the Settings pane: the current PIN, then the new one
  // twice. Rust checks the current PIN and allows a new one for two minutes.
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { fade } from 'svelte/transition';
  import PinDots from '$lib/components/lock/PinDots.svelte';
  import PinPad from '$lib/components/lock/PinPad.svelte';
  import { Button } from '$lib/components/ui/button';
  import { countdown, pastedPin, pinKey, PIN_LENGTH, waitMessage, wrongPinMessage, type Attempt } from '$lib/pin';

  let { done, cancel }: { done: () => void; cancel: () => void } = $props();

  // Each matches an animation in PinDots.
  const FILL = 220;
  const SHAKE = 420;
  const DRAIN_STEP = 40;

  const HEADINGS = { current: 'Enter your current PIN', create: 'Enter a new PIN', confirm: 'Confirm your new PIN' };

  let step = $state<keyof typeof HEADINGS>('current');
  let pin = $state('');
  let chosen = '';
  let effect = $state<'idle' | 'error'>('idle');
  let message = $state('');
  let announcement = $state('');
  let until = $state<number | null>(null);
  let now = $state(Date.now());
  let busy = false;
  let panel: HTMLElement | undefined = $state();
  let pad: PinPad | undefined = $state();

  const pause = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

  onMount(() => {
    panel?.focus({ preventScroll: true });
    panel?.scrollIntoView({ block: 'nearest' });
    // A wait from earlier tries still counts.
    void invoke<{ waitMs: number | null }>('lock_state').then(({ waitMs }) => {
      if (waitMs) until = Date.now() + waitMs;
    }).catch(() => {});
  });

  $effect(() => {
    const end = until;
    if (end === null) return;
    announcement = waitMessage(end - Date.now());
    const update = () => {
      now = Date.now();
      if (Date.now() < end) return;
      until = null;
      announcement = 'You can try again now.';
    };
    update();
    const timer = setInterval(update, 1000);
    return () => clearInterval(timer);
  });

  const accepting = () => !busy && until === null && effect === 'idle';

  function press(digit: string) {
    if (!accepting()) return;
    pad?.flash(digit);
    enter(pin + digit);
  }

  function erase() {
    if (!accepting() || !pin) return;
    pad?.flashErase();
    pin = pin.slice(0, -1);
  }

  function enter(value: string) {
    pin = value;
    if (value.length === PIN_LENGTH) void submit();
  }

  function next(to: keyof typeof HEADINGS, text = '') {
    pin = '';
    step = to;
    message = text;
    announcement = text || `${HEADINGS[to]}.`;
  }

  async function submit() {
    busy = true;
    const filled = pause(FILL);
    try {
      if (step === 'current') {
        const attempt = await invoke<Attempt>('verify_current_pin', { pin });
        await filled;
        if (attempt.ok) next('create');
        else {
          message = '';
          if (attempt.waitMs) until = Date.now() + attempt.waitMs;
          else announcement = message = wrongPinMessage(attempt.attemptsLeft);
          await reject();
        }
      } else if (step === 'create') {
        await filled;
        chosen = pin;
        next('confirm');
      } else if (pin === chosen) {
        await invoke('set_pin', { pin });
        await filled;
        done();
      } else {
        await filled;
        announcement = message = "Those PINs didn't match. Try again.";
        await reject();
        next('create', message);
      }
    } catch (cause) {
      await filled;
      announcement = message = String(cause);
      await reject();
      // The time to choose a new PIN may have run out, so start over.
      next('current', message);
    }
    busy = false;
  }

  async function reject() {
    effect = 'error';
    await pause(SHAKE);
    while (pin) {
      pin = pin.slice(0, -1);
      await pause(DRAIN_STEP);
    }
    effect = 'idle';
  }

  function keydown(event: KeyboardEvent) {
    const key = pinKey(event);
    if (key === null) return;
    // Also keeps Esc from closing Settings.
    event.preventDefault();
    if (key === 'erase') erase();
    else if (key === 'clear') {
      if (!pin) cancel();
      else if (accepting()) pin = '';
    } else if (!event.repeat) press(key.digit);
  }

  function paste(event: ClipboardEvent) {
    const pasted = pastedPin(event.clipboardData?.getData('text'));
    if (!pasted || !accepting()) return;
    event.preventDefault();
    enter(pasted);
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  class="change"
  role="group"
  aria-label="Change PIN"
  tabindex="-1"
  bind:this={panel}
  onkeydown={keydown}
  onpaste={paste}
  in:fade={{ duration: 160 }}
>
  <div class="words">
    <h3>{HEADINGS[step]}</h3>
    <p class:problem={message !== '' && until === null}>
      {#if until !== null}
        <span aria-hidden="true">Try again in {countdown(until - now)}</span>
      {:else}
        {message || '4 digits. Type them or use the keypad.'}
      {/if}
    </p>
  </div>
  <PinDots count={pin.length} {effect} compact />
  <PinPad bind:this={pad} {press} {erase} disabled={until !== null} compact />
  <Button variant="ghost" size="sm" onclick={cancel}>Cancel</Button>
  <p class="sr-only" aria-live="polite">{announcement}</p>
</div>

<style>
  .change {
    display: grid;
    justify-items: center;
    gap: 14px;
    padding: 16px;
    border-top: 1px solid var(--border);
  }
  .change:focus { outline: none; }
  .words { text-align: center; }
  h3 {
    margin: 0;
    font-size: var(--text-body);
    font-weight: 600;
    line-height: 1.2;
  }
  .words p {
    margin: 4px 0 0;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }
  .words .problem { color: var(--destructive); }
</style>

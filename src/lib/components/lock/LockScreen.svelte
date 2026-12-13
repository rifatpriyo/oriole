<script lang="ts">
  // The lock screen: entering the PIN, making the first one, and resetting a
  // forgotten one. Rust checks every PIN and has already hidden the services.
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, tick } from 'svelte';
  import { fade } from 'svelte/transition';
  import { APP_NAME } from '$lib/brand';
  import OrioleMark from '$lib/components/brand/OrioleMark.svelte';
  import ProgressRing from '$lib/components/brand/ProgressRing.svelte';
  import { Button } from '$lib/components/ui/button';
  import { lock } from '$lib/lock.svelte';
  import { easeOut, reducedMotion } from '$lib/motion';
  import { countdown, pastedPin, pinKey, PIN_LENGTH, waitMessage, wrongPinMessage } from '$lib/pin';
  import { serviceIcon, type Service } from '$lib/shell';
  import HoldButton from './HoldButton.svelte';
  import PinDots from './PinDots.svelte';
  import PinPad from './PinPad.svelte';

  let { services, done }: {
    services: Service[];
    /** The lock screen has cleared and service pages may be shown. */
    done: () => void;
  } = $props();

  // Each matches an animation in this file or in PinDots.
  const ENTRANCE = 700;
  const FILL = 220;
  const SHAKE = 420;
  const DRAIN_STEP = 40;
  const SLIDE = 240;
  const MERGE = 260;
  const RIPPLE = 500;
  const CLEAR = 320;
  const QUIET_CLEAR = 200;

  // The longer entrance plays once per launch; locking again only fades in.
  // Cleared once it has played, so later steps don't repeat it.
  let entrance = $state<'launch' | 'relock' | null>(lock.first ? 'launch' : 'relock');

  type Step = 'unlock' | 'create' | 'confirm' | 'forgot' | 'resetting';
  let step = $state<Step>(lock.hasPin ? 'unlock' : 'create');
  let pin = $state('');
  let repeat = $state('');
  let effect = $state<'idle' | 'error' | 'success'>('idle');
  let leaving = $state(false);
  let message = $state('');
  // What a screen reader hears. Kept apart from the text on screen, which
  // also holds a clock that changes every second.
  let announcement = $state('');
  let resetError = $state('');
  let busy = false;
  let disposed = false;

  let root: HTMLElement | undefined = $state();
  let forgotPanel: HTMLElement | undefined = $state();
  let pad: PinPad | undefined = $state();

  let now = $state(Date.now());
  let left = $derived(lock.wait ? Math.min(lock.wait.total, Math.max(0, lock.wait.until - now)) : 0);
  let waiting = $derived(lock.wait !== null);
  let entering = $derived(step === 'unlock' || step === 'create' || step === 'confirm');

  const pause = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

  onMount(() => {
    root?.focus({ preventScroll: true });
    const timer = setTimeout(() => (entrance = null), ENTRANCE);
    return () => {
      disposed = true;
      clearTimeout(timer);
    };
  });

  // The wait after too many wrong PINs. The clock on screen ticks each second,
  // and the ring around the mark drains with it.
  $effect(() => {
    const wait = lock.wait;
    if (!wait) return;
    announcement = waitMessage(wait.until - Date.now());
    const update = () => {
      now = Date.now();
      if (Date.now() < wait.until) return;
      lock.setWait(null);
      announcement = 'You can try again now.';
    };
    update();
    const timer = setInterval(update, 1000);
    return () => clearInterval(timer);
  });

  const current = () => (step === 'confirm' ? repeat : pin);

  function setCurrent(value: string) {
    if (step === 'confirm') repeat = value;
    else pin = value;
  }

  const accepting = () => entering && !busy && !waiting && effect === 'idle';

  function press(digit: string) {
    if (!accepting()) return;
    pad?.flash(digit);
    enter(current() + digit);
  }

  function erase() {
    if (!accepting() || !current()) return;
    pad?.flashErase();
    setCurrent(current().slice(0, -1));
  }

  function enter(value: string) {
    setCurrent(value);
    if (value.length === PIN_LENGTH) void submit();
  }

  function say(text: string) {
    message = text;
    announcement = text;
  }

  async function submit() {
    busy = true;
    // The last dot fills before anything else happens to it.
    const filled = pause(FILL);
    try {
      if (step === 'unlock') {
        const attempt = await lock.unlock(pin);
        await filled;
        if (attempt.ok) return await succeed();
        // A wait has its own words, from the effect above.
        if (attempt.waitMs) message = '';
        else say(wrongPinMessage(attempt.attemptsLeft));
        await reject();
      } else if (step === 'create') {
        await filled;
        entrance = null;
        message = '';
        announcement = 'Confirm your PIN.';
        repeat = '';
        step = 'confirm';
        await pause(SLIDE);
      } else if (repeat === pin) {
        await lock.create(pin);
        await filled;
        return await succeed();
      } else {
        await filled;
        say("Those PINs didn't match. Try again.");
        await reject();
        startOver();
      }
    } catch (cause) {
      await filled;
      say(cause instanceof Error ? cause.message : String(cause));
      await reject();
      if (step === 'confirm') startOver();
    }
    busy = false;
  }

  function startOver() {
    pin = '';
    step = 'create';
  }

  /** The dots shake, then empty one by one from the right. */
  async function reject() {
    effect = 'error';
    await pause(SHAKE);
    while (current()) {
      setCurrent(current().slice(0, -1));
      await pause(DRAIN_STEP);
    }
    effect = 'idle';
  }

  // Timers rather than animation events, which never come while the window is
  // minimised. The shell appears under the fading screen, and only once that
  // is gone does `done` let a native page in front of it.
  async function succeed() {
    const quiet = reducedMotion();
    effect = 'success';
    announcement = 'Unlocked.';
    if (!quiet) await pause(MERGE + RIPPLE);
    // oriole may have locked again meanwhile, with a new lock screen.
    if (disposed) return;
    lock.reveal();
    leaving = true;
    await pause(quiet ? QUIET_CLEAR : CLEAR);
    if (disposed) return;
    lock.open();
    done();
  }

  async function forgot() {
    if (busy) return;
    entrance = null;
    resetError = '';
    message = '';
    pin = '';
    step = 'forgot';
    await tick();
    forgotPanel?.focus({ preventScroll: true });
  }

  function cancelForgot() {
    step = 'unlock';
    root?.focus({ preventScroll: true });
  }

  async function reset() {
    step = 'resetting';
    announcement = 'Signing you out…';
    try {
      // On success this restarts oriole.
      await invoke('reset_pin_and_sign_out');
    } catch (cause) {
      resetError = String(cause);
      step = 'forgot';
    }
  }

  function keydown(event: KeyboardEvent) {
    const key = pinKey(event);
    if (step === 'forgot' && key === 'clear') {
      event.preventDefault();
      cancelForgot();
      return;
    }
    if (!entering || key === null) return;
    event.preventDefault();
    if (key === 'erase') erase();
    else if (key === 'clear') {
      if (accepting()) setCurrent('');
    } else if (!event.repeat) press(key.digit);
  }

  function paste(event: ClipboardEvent) {
    const pasted = pastedPin(event.clipboardData?.getData('text'));
    if (!pasted || !accepting()) return;
    event.preventDefault();
    enter(pasted);
  }

  /** Create leaves and returns on the left, Confirm on the right. */
  function slide(_: Element, side: -1 | 1) {
    return {
      duration: SLIDE,
      easing: easeOut,
      css: (t: number) =>
        `opacity: ${t};${reducedMotion() ? '' : ` transform: translateX(${(1 - t) * 24 * side}px);`}`,
    };
  }
</script>

<svelte:window onkeydown={keydown} onpaste={paste} />

{#snippet head(heading: string, help: string, count: number)}
  <h1>{heading}</h1>
  <p class="help" class:problem={message !== '' && !waiting}>
    {#if waiting}
      <span class="clock" aria-hidden="true">Try again in {countdown(left)}</span>
    {:else}
      {message || help}
    {/if}
  </p>
  <div class="entry"><PinDots {count} {effect} /></div>
{/snippet}

<section
  class="lock"
  class:leaving
  data-entrance={entrance}
  tabindex="-1"
  aria-label={lock.hasPin ? `${APP_NAME} is locked` : `Set up ${APP_NAME}`}
  bind:this={root}
>
  <div class="glow" aria-hidden="true"></div>
  <div class="glow drift" aria-hidden="true"></div>

  <div class="column">
    <div class="emblem" class:woken={effect === 'success'}>
      <span class="halo" aria-hidden="true"></span>
      {#if lock.wait}
        <svg class="wait" viewBox="0 0 96 96" aria-hidden="true" focusable="false" transition:fade={{ duration: 160 }}>
          <circle class="track" cx="48" cy="48" r="46" />
          <circle
            class="arc"
            cx="48"
            cy="48"
            r="46"
            pathLength="100"
            stroke-dasharray={`${((left / lock.wait.total) * 100).toFixed(2)} 100`}
            transform="rotate(-90 48 48)"
          />
        </svg>
      {/if}
      {#if effect === 'success'}<span class="ripple" aria-hidden="true"></span>{/if}
      <OrioleMark size={56} class="lock-mark" />
    </div>

    <div class="stack body">
      {#if entering}
        <div class="panel" transition:fade={{ duration: 160 }}>
          <div class="stack">
            {#if step === 'unlock'}
              <div class="head">
                {@render head('Enter your PIN', `${APP_NAME} is locked.`, pin.length)}
              </div>
            {:else if step === 'create'}
              <div class="head" transition:slide={-1}>
                {@render head(
                  'Create a PIN',
                  lock.resetIncomplete
                    ? `Some sign-ins could not be removed. ${APP_NAME} will try again next time it starts.`
                    : `You'll enter this each time ${APP_NAME} opens.`,
                  pin.length,
                )}
              </div>
            {:else}
              <div class="head" transition:slide={1}>
                {@render head('Confirm your PIN', 'Enter the same 4 digits again.', repeat.length)}
              </div>
            {/if}
          </div>
          <PinPad bind:this={pad} {press} {erase} intro={entrance === 'launch'} disabled={waiting} />
          {#if step === 'unlock'}
            <div class="forgot-link">
              <Button variant="link" size="sm" onclick={forgot}>Forgot PIN?</Button>
            </div>
          {/if}
        </div>
      {:else}
        <div
          class="panel reset"
          role="group"
          tabindex="-1"
          aria-label="Reset your PIN"
          aria-describedby={step === 'forgot' ? 'reset-help' : undefined}
          bind:this={forgotPanel}
          transition:fade={{ duration: 160 }}
        >
          {#if step === 'resetting'}
            <p class="working"><ProgressRing size={18} /> Signing you out…</p>
          {:else}
            <h1>Reset your PIN?</h1>
            <p id="reset-help">
              Resetting signs you out of every service in {APP_NAME}. You'll need to sign in to each one again.
              Your settings and downloaded files stay.
            </p>
            <ul aria-label="Services you will be signed out of">
              {#each services as service (service.id)}
                <li><img src={serviceIcon(service.id)} alt={service.name} width="20" height="20" draggable="false" /></li>
              {/each}
            </ul>
            <HoldButton text="Hold to reset" label="Hold to reset PIN and sign out of all services" onhold={reset} />
            {#if resetError}<p class="problem" role="alert">{resetError}</p>{/if}
            <Button variant="ghost" size="sm" onclick={cancelForgot}>Cancel</Button>
          {/if}
        </div>
      {/if}
    </div>
  </div>

  <p class="sr-only" aria-live="polite">{announcement}</p>
</section>

<style>
  .lock {
    position: absolute;
    inset: 0;
    z-index: 1;
    display: grid;
    place-items: center;
    overflow: hidden;
    background: var(--background);
    container-type: size;
    animation: lock-in 200ms var(--ease-out);
  }
  .lock:focus { outline: none; }
  @keyframes lock-in { from { opacity: 0; } }
  /* The shell fades in underneath while this goes. */
  .leaving {
    pointer-events: none;
    animation: lock-out 320ms var(--ease-out) both;
  }
  @keyframes lock-out { to { opacity: 0; transform: scale(1.02); } }

  /* Warm light behind the mark: gradients only, from the theme's accent. */
  .glow {
    position: absolute;
    inset: -20%;
    background: radial-gradient(circle at 50% 42%, color-mix(in srgb, var(--primary) 10%, transparent), transparent 52%);
    pointer-events: none;
  }
  .drift {
    background: radial-gradient(circle at 60% 60%, color-mix(in srgb, var(--primary) 6%, transparent), transparent 44%);
    animation: glow-drift 20s ease-in-out infinite;
  }
  @keyframes glow-drift {
    0%, 100% { transform: translate(-3%, -2%); }
    50% { transform: translate(4%, 3%); }
  }

  .column {
    --pin-key: 64px;
    --pin-gap: 12px;
    --emblem: 96px;
    position: relative;
    display: grid;
    justify-items: center;
    gap: 14px;
    width: min(100%, 320px);
  }
  .stack {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    width: 100%;
  }
  .stack > :global(*) { grid-area: 1 / 1; }
  /* As tall as the keypad step, so the mark stays put when the steps change. */
  .body { min-height: 436px; }
  .panel, .head {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    justify-items: center;
    align-content: start;
    text-align: center;
  }
  .panel { gap: 24px; }
  .head { gap: 4px; }
  .entry { margin-top: 18px; }

  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-heading);
    font-weight: 600;
    line-height: 1.2;
  }
  .help {
    min-height: 1.45em;
    margin: 0;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    text-wrap: balance;
  }
  .problem { color: var(--destructive); }
  .clock { color: var(--foreground); font-variant-numeric: tabular-nums; }
  .forgot-link { margin-top: -14px; }
  .forgot-link :global(button) { color: var(--muted-foreground); font-weight: 400; }

  .emblem {
    position: relative;
    display: grid;
    place-items: center;
    width: var(--emblem);
    height: var(--emblem);
    color: var(--primary);
  }
  .halo {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: radial-gradient(circle, color-mix(in srgb, var(--primary) 16%, transparent), transparent 70%);
  }
  .wait {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
    fill: none;
    stroke-width: 2;
  }
  .track { stroke: color-mix(in srgb, var(--primary) 18%, transparent); }
  .arc {
    stroke: var(--primary);
    stroke-linecap: round;
    transition: stroke-dasharray 1s linear;
  }
  .ripple {
    position: absolute;
    inset: 0;
    border: 2px solid var(--primary);
    border-radius: 50%;
    opacity: 0;
    /* Leaves the mark as the dots become one. */
    animation: ripple-out 500ms var(--ease-out) 260ms;
  }
  @keyframes ripple-out {
    from { opacity: 0.5; transform: scale(0.5); }
    to { opacity: 0; transform: scale(3); }
  }
  .woken :global(.lock-mark) { animation: mark-lift 420ms var(--ease-out) 260ms; }
  @keyframes mark-lift { 45% { transform: scale(1.06); } }

  [data-entrance='launch'] .emblem { animation: rise 400ms var(--ease-out) both; }
  [data-entrance='launch'] .head { animation: rise 280ms var(--ease-out) 120ms both; }
  [data-entrance='launch'] .entry { animation: rise 280ms var(--ease-out) 160ms both; }
  [data-entrance='launch'] .forgot-link { animation: rise 280ms var(--ease-out) 360ms both; }
  @keyframes rise { from { opacity: 0; transform: translateY(8px); } }
  [data-entrance='relock'] .entry { animation: entry-rise 200ms var(--ease-out); }
  @keyframes entry-rise { from { transform: translateY(6px); } }

  .reset {
    align-content: center;
    gap: 14px;
  }
  .reset:focus { outline: none; }
  .reset p { margin: 0; color: var(--muted-foreground); font-size: var(--text-secondary); text-wrap: pretty; }
  .reset .problem { color: var(--destructive); }
  .reset .working {
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--foreground);
    font-size: var(--text-body);
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li img { display: block; width: 20px; height: 20px; object-fit: contain; }

  /* Down to a 440 px window, everything still fits without scrolling. */
  @container (max-height: 610px) {
    .column {
      --pin-key: 52px;
      --pin-gap: 5px;
      --emblem: 52px;
      gap: 4px;
    }
    .body { min-height: 328px; }
    .panel { gap: 10px; }
    .head { gap: 1px; }
    .entry { margin-top: 6px; }
    .forgot-link { margin-top: -8px; }
    .reset { gap: 12px; }
    .emblem :global(.lock-mark) { width: 27px; height: 40px; }
  }

  /* Fades and colour only, and the light stands still. */
  @media (prefers-reduced-motion: reduce) {
    .leaving { animation-duration: 200ms; }
    .drift, .ripple,
    .woken :global(.lock-mark),
    [data-entrance='relock'] .entry { animation: none; }
    @keyframes lock-out { to { opacity: 0; } }
    @keyframes rise { from { opacity: 0; } }
  }

  @media (forced-colors: active) {
    .glow, .halo { display: none; }
    .track { stroke: GrayText; }
    .arc { stroke: Highlight; }
    .clock, .problem { color: CanvasText; }
  }
</style>

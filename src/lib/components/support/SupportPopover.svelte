<script lang="ts">
  // The card under the coffee button: a bug report, and below it one quiet line
  // about buying a coffee. Rust has hidden the service page before this is drawn,
  // because a native page would cover it. See docs/DESIGN.md before making the
  // coffee any louder.
  import ArrowUpRightIcon from '@lucide/svelte/icons/arrow-up-right';
  import BugIcon from '@lucide/svelte/icons/bug';
  import CheckIcon from '@lucide/svelte/icons/check';
  import MailIcon from '@lucide/svelte/icons/mail';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, onMount, tick } from 'svelte';
  import { fade, type TransitionConfig } from 'svelte/transition';
  import { APP_NAME } from '$lib/brand';
  import { support } from '$lib/cards.svelte';
  import { Button } from '$lib/components/ui/button';
  import { lock } from '$lib/lock.svelte';
  import { easeOut, reducedMotion } from '$lib/motion';
  import { LONGEST_SUMMARY, Report, type ReportKind } from '$lib/report.svelte';
  import { keepTabInside } from '$lib/tabStops';
  import CoffeeCup from './CoffeeCup.svelte';

  let { gone }: {
    /** The card has faded out, so the service page may come back. */
    gone: () => void;
  } = $props();

  /** The summary's length is shown once its end is near. */
  const COUNT_FROM = 160;

  let card: HTMLElement;
  let field: HTMLTextAreaElement;
  let scroller: HTMLElement;
  let band: HTMLElement;
  let tiles: HTMLElement;

  const report = new Report();
  /** What just opened. It is confirmed for a moment. */
  let sent = $state<ReportKind | null>(null);
  let supportError = $state('');
  let opening = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  onMount(() => {
    if (support.start === 'coffee') {
      scroller.scrollTop = scroller.scrollHeight;
      band.querySelector('button')?.focus({ preventScroll: true });
    } else {
      field.focus({ preventScroll: true });
    }
  });
  onDestroy(() => clearTimeout(timer));

  async function send(kind: ReportKind) {
    if (opening || sent) return;
    opening = true;
    const done = await report.open(kind);
    opening = false;
    if (!done || !support.open) return;
    // The tiles step aside, so the card keeps the keyboard for them.
    if (tiles.contains(document.activeElement)) card.focus({ preventScroll: true });
    sent = kind;
    timer = setTimeout(async () => {
      report.summary = '';
      sent = null;
      await tick();
      if (document.activeElement === card) tiles.querySelector<HTMLElement>(`[data-kind=${kind}]`)?.focus({ preventScroll: true });
    }, 1600);
  }

  async function buyCoffee() {
    supportError = '';
    try {
      await invoke('open_link', { target: { kind: 'support' } });
    } catch (cause) {
      supportError = String(cause);
    }
  }

  // A stray click doesn't lose what was written. A second one is meant.
  let nudged = false;
  function pressBeside() {
    if (sent || nudged || !report.summary.trim()) return support.hide();
    nudged = true;
    card.animate(
      reducedMotion()
        ? [{ opacity: 1 }, { opacity: 0.8 }, { opacity: 1 }]
        : [{ transform: 'none' }, { transform: 'translateX(-2px)' }, { transform: 'translateX(2px)' }, { transform: 'none' }],
      { duration: 160, easing: 'linear' },
    );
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
      css: (t, u) => `opacity: ${t};${still ? '' : ` transform: scale(${1 - 0.02 * u});`}`,
    };
  }

  const quick = { duration: 160, easing: easeOut };
</script>

{#snippet tile(kind: ReportKind, label: string, needs: string, Icon: typeof BugIcon)}
  <button type="button" class="tile" data-kind={kind} aria-labelledby="report-{kind}" aria-describedby="report-{kind}-needs"
    onclick={() => send(kind)}>
    <Icon size={18} strokeWidth={1.75} aria-hidden="true" />
    <span class="away"><ArrowUpRightIcon size={12} aria-hidden="true" /></span>
    <span class="label" id="report-{kind}">{label}</span>
    <span class="needs" id="report-{kind}-needs">{needs}</span>
  </button>
{/snippet}

<div class="layer">
  <!-- Esc does the same for the keyboard, which stays in the card until it leaves. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="scrim" onpointerdown={pressBeside} onmousedown={(event) => event.preventDefault()}
    out:clear onoutroend={gone}></div>

  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div id="support-card" class="card" role="dialog" aria-modal="true" aria-labelledby="support-title" tabindex="-1"
    bind:this={card} onkeydown={(event) => keepTabInside(event, card)} out:leave>
    <div class="scroller" tabindex="-1" bind:this={scroller}>
      <section>
        <header class="part">
          <span class="emblem" aria-hidden="true"><BugIcon size={16} strokeWidth={2} /></span>
          <div>
            <h2 id="support-title">Report a bug</h2>
            <p>Found something broken? Tell me what happened and I'll look into it.</p>
          </div>
        </header>

        <div class="part field">
          <textarea
            rows="2"
            maxlength={LONGEST_SUMMARY}
            aria-label="What went wrong?"
            placeholder="What went wrong? (optional)"
            readonly={sent !== null}
            bind:this={field}
            bind:value={report.summary}
            oninput={() => (nudged = false)}
          ></textarea>
          {#if report.summary.length >= COUNT_FROM}
            <span class="count" aria-hidden="true" transition:fade={quick}>{report.summary.length} / {LONGEST_SUMMARY}</span>
          {/if}
        </div>

        <div class="part">
          <div class="choice">
            <div class="tiles" class:aside={sent !== null} inert={sent !== null} bind:this={tiles}>
              {@render tile('issue', 'Open an issue', 'Needs a GitHub account', BugIcon)}
              {@render tile('email', 'Send an email', 'No account needed', MailIcon)}
            </div>
            <p class="sent" role="status">
              {#if sent}
                <span transition:fade={quick}>
                  <CheckIcon size={16} strokeWidth={2.25} aria-hidden="true" />
                  {sent === 'issue' ? 'Opened in your browser' : 'Opened in your email app'}
                </span>
              {/if}
            </p>
          </div>
          {#if report.error}<p class="error" role="alert">{report.error}</p>{/if}
          <p class="caption">
            Both include your {APP_NAME} and system versions, your theme and sidebar position, and nothing else.
          </p>
          <div class="copy">
            <Button variant="ghost" size="xs" onclick={() => report.copy()}>Copy details</Button>
            <span class="caption" aria-live="polite">
              {#if report.copied}<span transition:fade={quick}>Copied</span>{/if}
            </span>
          </div>
        </div>
      </section>

      <div class="coffee">
        <div class="band" bind:this={band}>
          <span class="cup" aria-hidden="true"><CoffeeCup size={18} /></span>
          <div>
            <p class="lead">Enjoying {APP_NAME}?</p>
            <p>If it's made your day a little calmer, you can buy me a coffee.</p>
          </div>
          <Button variant="ghost" size="sm" class="buy" onclick={buyCoffee}>
            Buy me a coffee <ArrowUpRightIcon class="size-3" aria-hidden="true" />
          </Button>
          {#if supportError}<p class="error" role="alert">{supportError}</p>{/if}
          <p class="caption">Totally optional. {APP_NAME} stays free, with every feature.</p>
        </div>
      </div>
    </div>
    <span class="caret" aria-hidden="true"></span>
  </div>
</div>

<style>
  .layer {
    /* From the window's right edge to the middle of the coffee button: three
       window buttons of 46 px, the 13 px of the line, and half the button. */
    --button: 174px;
    /* The card ends where the button does, as long as it fits. */
    --right: max(12px, min(var(--button) - 23px, 100vw - 360px - 16px));
    /* From the card's right edge to the middle of the button. */
    --caret: calc(var(--button) - var(--right));
    position: absolute;
    inset: 0;
    z-index: 1;
    overflow: hidden;
  }
  /* A Mac has no window buttons there: half the button, and the bar's 6 px. */
  :global(html[data-platform='macos']) .layer { --button: 29px; }
  .scrim {
    position: absolute;
    inset: 0;
    background: color-mix(in srgb, var(--background) 55%, transparent);
    animation: appear var(--duration) var(--ease-out);
  }

  .card {
    position: absolute;
    top: 8px;
    right: var(--right);
    display: flex;
    box-sizing: border-box;
    width: min(360px, calc(100% - 24px));
    max-height: calc(100% - 24px);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--popover);
    color: var(--popover-foreground);
    transform-origin: calc(100% - var(--caret)) -5px;
    animation: card-in 220ms var(--ease-out);
  }
  .card:focus { outline: none; }
  /* The same quiet lit edge as the other cards'. It draws from the button outwards. */
  .card::before {
    content: '';
    position: absolute;
    top: 0;
    inset-inline: 24px;
    height: 1px;
    background: color-mix(in srgb, var(--primary) 18%, transparent);
    transform-origin: calc(100% + 24px - var(--caret)) center;
    animation: edge-draw 320ms var(--ease-in-out) 40ms backwards;
  }
  /* Half a square on its corner, over the card's edge. */
  .caret {
    position: absolute;
    top: -6px;
    right: calc(var(--caret) - 6px);
    box-sizing: border-box;
    width: 10px;
    height: 10px;
    border: solid var(--border);
    border-width: 1px 0 0 1px;
    border-top-left-radius: 2px;
    background: var(--popover);
    clip-path: polygon(0 0, 100% 0, 0 100%);
    transform: rotate(45deg);
    pointer-events: none;
  }

  .scroller {
    flex: 1;
    min-width: 0;
    padding: 20px;
    overflow: hidden auto;
    border-radius: inherit;
    scrollbar-width: thin;
    scrollbar-color: var(--input) transparent;
  }
  .scroller:focus { outline: none; }
  h2, p { margin: 0; }
  p { color: var(--muted-foreground); font-size: var(--text-secondary); text-wrap: pretty; }

  section { display: grid; gap: 16px; }
  header { display: flex; gap: 12px; }
  .emblem {
    display: grid;
    flex: none;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 8px;
    background: color-mix(in srgb, var(--primary) 10%, transparent);
    color: var(--primary);
  }
  h2 { margin-bottom: 2px; font-family: var(--font-display); font-size: var(--text-heading); font-weight: 600; line-height: 1.3; }

  .field { position: relative; display: grid; }
  textarea {
    box-sizing: border-box;
    width: 100%;
    /* Two lines, growing to five. */
    min-height: 58px;
    max-height: 118px;
    padding: 8px 10px;
    border: 1px solid var(--input);
    border-radius: 8px;
    background: var(--background);
    color: var(--foreground);
    font: inherit;
    font-size: var(--text-body);
    line-height: 20px;
    resize: none;
    field-sizing: content;
    scrollbar-width: thin;
    scrollbar-color: var(--input) transparent;
  }
  textarea::placeholder { color: var(--muted-foreground); opacity: 1; }
  textarea:focus-visible { outline: 2px solid var(--ring); outline-offset: -1px; }
  /* In the gap below the field, so nothing moves when it comes. */
  .count {
    position: absolute;
    top: 100%;
    right: 2px;
    color: var(--muted-foreground);
    font-size: var(--text-badge);
    font-variant-numeric: tabular-nums;
    line-height: 16px;
  }

  .choice { display: grid; }
  .choice > * { grid-area: 1 / 1; }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(136px, 1fr));
    gap: 8px;
    transition: opacity var(--duration) var(--ease-out);
  }
  .tiles.aside { opacity: 0; }
  .tile {
    position: relative;
    display: grid;
    align-content: start;
    justify-items: start;
    padding: 12px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: transparent;
    color: var(--foreground);
    font: inherit;
    text-align: start;
    cursor: default;
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      transform var(--duration-fast) var(--ease-out);
  }
  .tile > :global(svg) { margin-bottom: 8px; }
  .label { font-size: var(--text-body); font-weight: 500; line-height: 20px; }
  .needs { color: var(--muted-foreground); font-size: var(--text-caption); line-height: 16px; }
  .away {
    position: absolute;
    top: 10px;
    right: 10px;
    color: var(--muted-foreground);
    opacity: 0;
    transition: opacity var(--duration-fast) var(--ease-out), transform var(--duration-fast) var(--ease-out);
  }
  .tile:focus-visible { outline: 2px solid var(--ring); outline-offset: -1px; }
  .tile:focus-visible .away { opacity: 1; }
  @media (hover: hover) and (pointer: fine) {
    .tile:hover { border-color: var(--input); background: var(--accent); }
    .tile:hover .away { opacity: 1; transform: translate(1px, -1px); }
  }
  .tile:active { background: var(--selected); transform: scale(0.98); }

  .sent { align-self: center; justify-self: center; pointer-events: none; }
  .sent span { display: flex; align-items: center; gap: 8px; color: var(--foreground); font-size: var(--text-body); }
  .sent :global(svg) { color: var(--primary); }

  /* The address in it can be selected and copied. */
  .error { margin-top: 8px; color: var(--destructive); user-select: text; overflow-wrap: anywhere; }
  .caption { color: var(--muted-foreground); font-size: var(--text-caption); }
  p.caption { margin-top: 10px; }
  .copy { display: flex; align-items: center; gap: 8px; margin: 2px 0 0 -8px; }

  .coffee { margin-top: 16px; padding-top: 16px; border-top: 1px solid var(--border); }
  .band {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    column-gap: 12px;
    padding: 14px;
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--primary) 5%, transparent);
  }
  .band > :global(*) { grid-column: 2; justify-self: start; }
  .band > .cup {
    --steam: steam-drift;
    --steam-time: 400ms;
    --steam-wait: 380ms;
    display: grid;
    grid-column: 1;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: color-mix(in srgb, var(--primary) 10%, transparent);
    color: var(--primary);
  }
  .lead { color: var(--foreground); font-size: var(--text-body); font-weight: 500; }
  /* The button's words line up with the text above it. */
  .band :global(.buy) { margin: 6px 0 0 -10px; }
  .band p.caption { margin-top: 6px; }

  .part, .coffee { animation: rise var(--duration) var(--ease-out) backwards; }
  .part:nth-child(2) { animation-delay: 30ms; }
  .part:nth-child(3) { animation-delay: 60ms; }
  .coffee { animation-delay: 120ms; }

  @keyframes appear {
    from { opacity: 0; }
  }
  @keyframes card-in {
    from { opacity: 0; transform: translateY(-4px) scale(0.96); }
  }
  @keyframes edge-draw {
    from { transform: scaleX(0); }
  }
  @keyframes rise {
    from { opacity: 0; transform: translateY(4px); }
  }
  @media (prefers-reduced-motion: reduce) {
    .card { animation-name: appear; }
    .card::before, .part, .coffee { animation: none; }
    .tile:active, .tile:hover .away { transform: none; }
  }

  @media (forced-colors: active) {
    .scrim { background: Canvas; }
    .card { border-color: CanvasText; background: Canvas; color: CanvasText; }
    .card::before { background: transparent; }
    .caret { border-color: CanvasText; background: Canvas; }
    p, .count, .caption, .needs, .away { color: CanvasText; }
    .emblem, .band > .cup { background: Canvas; color: CanvasText; }
    textarea { border-color: FieldText; background: Field; color: FieldText; }
    .tile { border-color: ButtonText; color: ButtonText; }
    .tile:focus-visible { outline-color: Highlight; }
    .coffee { border-top-color: CanvasText; }
    .band { border: 1px solid CanvasText; background: Canvas; }
  }
</style>

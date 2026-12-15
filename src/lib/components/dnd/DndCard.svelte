<script lang="ts">
  // The Do not disturb dial, over the content area near its button. Rust has
  // hidden the service page before this is drawn, because a native page would
  // cover it. A click beside the card closes it, on the rail too.
  import { onMount } from 'svelte';
  import type { TransitionConfig } from 'svelte/transition';
  import { dial } from '$lib/cards.svelte';
  import { dndUntil } from '$lib/dnd';
  import { dnd } from '$lib/dnd.svelte';
  import { lock } from '$lib/lock.svelte';
  import { easeOut, reducedMotion } from '$lib/motion';
  import DndControls from './DndControls.svelte';

  let { gone }: {
    /** The card has faded out, so the service page may come back. */
    gone: () => void;
  } = $props();

  let card: HTMLElement;
  let controls: DndControls;

  onMount(() => controls.focus());

  /** Tab stays inside the card. */
  function keydown(event: KeyboardEvent) {
    if (event.key !== 'Tab') return;
    const stops = [...card.querySelectorAll<HTMLElement>('button:not(:disabled), [tabindex="0"]')];
    const first = stops[0];
    const last = stops.at(-1);
    const at = document.activeElement;
    if (event.shiftKey && (at === first || at === card)) {
      event.preventDefault();
      last?.focus();
    } else if (!event.shiftKey && at === last) {
      event.preventDefault();
      first?.focus();
    }
  }

  // When Do not disturb ends, the button under the keyboard may go away. The dial takes over then.
  $effect(() => {
    void dnd.current;
    requestAnimationFrame(() => {
      if (dial.open && document.activeElement === document.body) controls?.focus();
    });
  });

  // Locking takes the card away at once, so nothing is left over the lock screen.
  function clear(_: Element): TransitionConfig {
    const duration = lock.phase !== 'open' ? 0 : reducedMotion() ? 120 : 180;
    return { duration, easing: easeOut, css: (t) => `opacity: ${t};` };
  }

  /** After a choice the card steps back. Closed without one, it sinks. */
  function leave(_: Element): TransitionConfig {
    const still = reducedMotion();
    const chosen = dnd.dialChosen;
    return {
      duration: lock.phase !== 'open' ? 0 : still ? 120 : chosen ? 200 : 180,
      easing: easeOut,
      css: (t, u) => {
        if (still) return `opacity: ${t};`;
        return `opacity: ${t}; transform: ${chosen ? `scale(${1 - 0.02 * u})` : `translateY(${4 * u}px)`};`;
      },
    };
  }
</script>

<div class="layer">
  <!-- Esc does the same for the keyboard, which stays in the card until it leaves. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="beside" onpointerdown={() => dnd.closeDial()} onmousedown={(event) => event.preventDefault()}></div>
  <div class="scrim" out:clear></div>

  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="card"
    role="dialog"
    aria-modal="true"
    aria-labelledby="dnd-dial-title"
    aria-describedby="dnd-dial-state"
    tabindex="-1"
    bind:this={card}
    onkeydown={keydown}
    out:leave
    onoutroend={gone}
  >
    <header>
      <h2 id="dnd-dial-title">Do not disturb</h2>
      <p id="dnd-dial-state">{dnd.current.on ? `On ${dndUntil(dnd.current)}` : 'Off'}</p>
    </header>
    <DndControls bind:this={controls} enter done={() => dnd.closeDial(true)} />
  </div>
</div>

<style>
  /* Where the content area begins, whichever side the rail is on. */
  .layer {
    --top: 0px;
    --right: 0px;
    --bottom: 0px;
    --left: var(--rail-width);
    position: absolute;
    inset: 0;
    z-index: 1;
    overflow: hidden;
  }
  :global(html[data-rail='right']) .layer { --left: 0px; --right: var(--rail-width); }
  :global(html[data-rail='top']) .layer { --left: 0px; --top: var(--rail-width); }
  :global(html[data-rail='bottom']) .layer { --left: 0px; --bottom: var(--rail-width); }

  .beside { position: absolute; inset: 0; }
  .scrim {
    position: absolute;
    inset: var(--top) var(--right) var(--bottom) var(--left);
    background: color-mix(in srgb, var(--background) 55%, transparent);
    pointer-events: none;
    animation: appear 200ms var(--ease-out);
  }

  /* The Do not disturb button is near the rail's far end, so that is the corner the card takes. */
  .card {
    position: absolute;
    bottom: calc(var(--bottom) + 16px);
    left: calc(var(--left) + 16px);
    display: grid;
    gap: 12px;
    box-sizing: border-box;
    width: min(320px, calc(100% - var(--left) - var(--right) - 32px));
    max-height: calc(100% - var(--top) - var(--bottom) - 32px);
    padding: 16px 20px 20px;
    overflow: hidden auto;
    border: 1px solid var(--border);
    border-radius: calc(var(--radius) * 1.5);
    background: var(--card);
    color: var(--card-foreground);
    scrollbar-width: thin;
    scrollbar-color: var(--input) transparent;
    transform-origin: left bottom;
    animation: card-in 260ms var(--ease-out) backwards;
  }
  .card:focus { outline: none; }
  :global(html:not([data-rail='left'])) .card {
    right: calc(var(--right) + 16px);
    left: auto;
    transform-origin: right bottom;
  }
  :global(html[data-rail='top']) .card {
    top: calc(var(--top) + 16px);
    bottom: auto;
    transform-origin: right top;
  }

  header { text-align: center; }
  h2, p { margin: 0; }
  h2 { color: var(--primary); font-size: var(--text-caption); font-weight: 400; letter-spacing: 0.04em; }
  p { color: var(--muted-foreground); font-size: var(--text-secondary); font-variant-numeric: tabular-nums; }

  /* A low window: the dial and its buttons lie side by side. */
  @media (max-height: 579px) {
    .card {
      gap: 8px;
      width: min(460px, calc(100% - var(--left) - var(--right) - 32px));
      padding: 12px 16px;
    }
    .card > :global(.controls) { grid-template-columns: auto minmax(0, 1fr); align-items: center; }
    .card :global(.chips), .card :global(.actions) { flex-wrap: wrap; }
    .card :global(.chip) { flex: 1 0 40%; }
    .card :global(.ends) { flex-direction: column; align-items: center; }
    .card :global(.main) { padding-inline: 4px; font-size: var(--text-secondary); }
  }

  @keyframes appear {
    from { opacity: 0; }
  }
  @keyframes card-in {
    from { opacity: 0; transform: translateY(8px) scale(0.97); }
  }
  @media (prefers-reduced-motion: reduce) {
    .scrim, .card { animation: appear 120ms var(--ease-out); }
  }

  @media (forced-colors: active) {
    .scrim { background: Canvas; }
    .card { border-color: CanvasText; background: Canvas; }
    h2, p { color: CanvasText; }
  }
</style>

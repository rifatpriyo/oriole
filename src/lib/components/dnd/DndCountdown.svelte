<script lang="ts">
  // The title bar's countdown, there only while Do not disturb is on. It opens
  // the dial. The digits change without moving, so that it stays calm.
  import MoonIcon from '@lucide/svelte/icons/moon';
  import type { TransitionConfig } from 'svelte/transition';
  import { countdownLabel, countdownWords, dndLeft, dndUntil } from '$lib/dnd';
  import { dnd } from '$lib/dnd.svelte';
  import { easeOut, reducedMotion } from '$lib/motion';
  import { tooltip } from '$lib/nativeTooltip';

  let { disabled = false, open }: { disabled?: boolean; open: () => void } = $props();

  /** It came while the title bar was already there, so it may be noticed. */
  let arriving = $state(false);

  // What it showed last, so that it doesn't change on its way out.
  let shown = $state.raw({ ...dnd.current });
  $effect.pre(() => {
    if (dnd.current.on) shown = dnd.current;
  });

  let left = $derived(dndLeft(shown, dnd.now));
  let ending = $derived(shown.until !== null && shown.until - dnd.now <= 60_000);

  /** It grows from the window buttons' side, and shrinks back to it. */
  function widen(node: Element, { leaving }: { leaving: boolean }): TransitionConfig {
    const still = reducedMotion();
    const width = node.getBoundingClientRect().width;
    return {
      duration: leaving ? 200 : 240,
      easing: easeOut,
      css: (t) => `opacity: ${t};${still ? '' : ` width: ${t * width}px;`}`,
    };
  }
</script>

{#if dnd.current.on}
  <span
    class="slot"
    class:arriving
    in:widen={{ leaving: false }}
    out:widen={{ leaving: true }}
    onintrostart={() => (arriving = true)}
  >
    <button
      type="button"
      class:ending
      {disabled}
      aria-haspopup="dialog"
      aria-label={`Do not disturb, ${countdownWords(shown.until, dnd.now)}. Open Do not disturb`}
      use:tooltip={`Do not disturb ${dndUntil(shown)}`}
      onclick={open}
    >
      <span class="moon" aria-hidden="true">
        {#if left !== null}
          <svg viewBox="0 0 22 22" focusable="false">
            <circle class="track" cx="11" cy="11" r="10" />
            <circle
              class="arc"
              cx="11"
              cy="11"
              r="10"
              pathLength="100"
              stroke-dasharray={`${(left * 100).toFixed(2)} 100`}
              stroke-dashoffset={((left - 1) * 100).toFixed(2)}
              transform="rotate(-90 11 11)"
            />
          </svg>
        {/if}
        <MoonIcon size={14} strokeWidth={2} />
      </span>
      <span class="digits" aria-hidden="true">{countdownLabel(shown.until, dnd.now)}</span>
    </button>
  </span>
{/if}

<style>
  .slot {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: flex-end;
    overflow: hidden;
  }
  button {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
    height: 26px;
    margin-inline: 4px 6px;
    padding: 0 10px 0 2px;
    border: 0;
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--caption-mark) 12%, transparent);
    color: var(--caption-mark);
    font-size: var(--text-caption);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    cursor: default;
    /* Colour only, even when pressed, as the caption buttons are. */
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      color var(--duration-fast) ease;
  }
  @media (hover: hover) and (pointer: fine) {
    button:hover { background: color-mix(in srgb, var(--caption-mark) 18%, transparent); }
  }
  button:active { background: color-mix(in srgb, var(--caption-mark) 24%, transparent); }
  button:focus-visible { outline: 2px solid var(--ring); outline-offset: -2px; }

  .moon { position: relative; display: grid; place-items: center; width: 22px; height: 22px; }
  svg {
    position: absolute;
    inset: 0;
    fill: none;
    stroke-width: 1.5;
  }
  .track { stroke: color-mix(in srgb, currentColor 22%, transparent); }
  /* The gap opens at the top and grows clockwise, as around the rail's moon. */
  .arc { stroke: currentColor; stroke-linecap: round; }
  .ending .digits { color: var(--caption-text); }

  @media (prefers-reduced-motion: no-preference) {
    .arriving .digits { animation: digits-rise var(--duration) var(--ease-out) 120ms backwards; }
  }
  @keyframes digits-rise {
    from { opacity: 0; transform: translateY(4px); }
  }

  @media (forced-colors: active) {
    button { border: 1px solid ButtonText; background: ButtonFace; color: ButtonText; }
    button:hover { background: Highlight; color: HighlightText; forced-color-adjust: none; }
    .track { stroke: GrayText; }
    .ending .digits { color: inherit; }
  }
</style>

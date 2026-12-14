<script lang="ts">
  // The title bar's update button, there only while an update is waiting. It
  // arrives once and then holds still. Only the title bar changes width for
  // it, so no service page is resized.
  import CircleArrowUpIcon from '@lucide/svelte/icons/circle-arrow-up';
  import type { TransitionConfig } from 'svelte/transition';
  import { APP_NAME } from '$lib/brand';
  import { easeInOut, easeOut, reducedMotion } from '$lib/motion';
  import { tooltip } from '$lib/nativeTooltip';
  import { updates } from '$lib/updates.svelte';

  let { disabled = false, open }: { disabled?: boolean; open: () => void } = $props();

  const WIDTH = 46;
  /** It came while the title bar was already there, so it may be noticed. */
  let arriving = $state(false);

  function widen(_: Element, { leaving }: { leaving: boolean }): TransitionConfig {
    const still = reducedMotion();
    return {
      duration: leaving ? 160 : 240,
      easing: leaving ? easeOut : easeInOut,
      css: (t) => {
        if (still) return `opacity: ${t};`;
        return `width: ${t * WIDTH}px;${leaving ? ` opacity: ${t};` : ''}`;
      },
    };
  }
</script>

{#if updates.offered}
  {@const version = updates.offered.version}
  <span
    class="slot"
    class:arriving
    in:widen={{ leaving: false }}
    out:widen={{ leaving: true }}
    onintrostart={() => (arriving = true)}
  >
    <button
      type="button"
      data-update-button
      {disabled}
      aria-label={`Update to ${APP_NAME} ${version}`}
      aria-haspopup="dialog"
      use:tooltip={`${APP_NAME} ${version} is ready`}
      onclick={open}
    >
      <span class="icon" aria-hidden="true">
        <CircleArrowUpIcon size={16} strokeWidth={2} />
        <span class="dot"></span>
      </span>
    </button>
  </span>
{/if}

<style>
  .slot {
    display: flex;
    flex: none;
    width: 46px;
    overflow: hidden;
  }
  button {
    display: grid;
    flex: none;
    place-items: center;
    width: 46px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--caption-text);
    cursor: default;
    /* Colour only, even when pressed, as the caption buttons are. */
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      color var(--duration-fast) ease;
  }
  @media (hover: hover) and (pointer: fine) {
    button:hover { background: var(--accent); }
  }
  button:active { background: var(--selected); }
  button:focus-visible { outline: 2px solid var(--ring); outline-offset: -2px; }

  .icon { position: relative; display: grid; }
  .dot {
    position: absolute;
    top: -2px;
    right: -3px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--primary);
    box-shadow: 0 0 0 2px var(--rail);
  }

  @media (prefers-reduced-motion: no-preference) {
    .arriving .icon { animation: icon-rise var(--duration) var(--ease-out) 120ms backwards; }
    .arriving .dot { animation: dot-pop 260ms var(--ease-out) 280ms backwards; }
  }
  @keyframes icon-rise {
    from { opacity: 0; transform: translateY(4px); }
  }
  @keyframes dot-pop {
    from { opacity: 0; transform: scale(0.6); }
    60% { opacity: 1; transform: scale(1.1); }
    to { transform: none; }
  }

  @media (forced-colors: active) {
    button { color: ButtonText; }
    button:hover { background: Highlight; color: HighlightText; forced-color-adjust: none; }
    .dot { background: Highlight; forced-color-adjust: none; }
  }
</style>

<script lang="ts">
  // The Do not disturb button's picture: a bell that swings into a moon, with
  // an arc around it for the time left. Decorative: the button says the rest.
  import BellIcon from '@lucide/svelte/icons/bell';
  import MoonIcon from '@lucide/svelte/icons/moon';
  import { fade } from 'svelte/transition';
  import { dndLeft } from '$lib/dnd';
  import { dnd } from '$lib/dnd.svelte';

  // What it shows when it first appears is not news, so only later changes move.
  const before = dnd.changes;
  let animate = $derived(dnd.changes !== before);

  let now = $state(Date.now());
  let left = $derived(dnd.current.on ? dndLeft(dnd.current, now) : null);
  let ending = $derived(left !== null && dnd.current.until !== null && dnd.current.until - now <= 60_000);

  $effect(() => {
    if (!dnd.current.on || dnd.current.until === null) return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });
</script>

<span class="dnd" class:on={dnd.current.on} class:animate class:ending aria-hidden="true">
  {#if left !== null}
    <svg class="time" viewBox="0 0 44 44" focusable="false" transition:fade={{ duration: 240 }}>
      <circle class="track" cx="22" cy="22" r="21" />
      <circle
        class="arc"
        cx="22"
        cy="22"
        r="21"
        pathLength="100"
        stroke-dasharray={`${(left * 100).toFixed(2)} 100`}
        stroke-dashoffset={((left - 1) * 100).toFixed(2)}
        transform="rotate(-90 22 22)"
      />
    </svg>
  {/if}
  {#if animate && dnd.current.on}<span class="ripple"></span>{/if}
  <span class="bell"><BellIcon size={22} strokeWidth={1.75} /></span>
  <span class="moon">
    <MoonIcon size={22} strokeWidth={1.75} />
    <span class="star"></span><span class="star"></span><span class="star"></span>
  </span>
</span>

<style>
  .dnd {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    pointer-events: none;
  }
  .bell, .moon {
    position: relative;
    display: grid;
    grid-area: 1 / 1;
  }
  .moon { color: var(--primary); opacity: 0; }
  .on .moon { opacity: 1; }
  .on .bell { opacity: 0; }
  /* The bell hangs from its top. */
  .bell { transform-origin: 50% 10%; }

  .star {
    position: absolute;
    width: 2px;
    height: 2px;
    border-radius: 50%;
    background: var(--primary);
    opacity: 0.4;
  }
  .star:nth-of-type(1) { top: 2px; right: 3px; }
  .star:nth-of-type(2) { top: 6px; right: -1px; }
  .star:nth-of-type(3) { top: -2px; right: -2px; }

  .time {
    position: absolute;
    inset: 1px;
    width: calc(100% - 2px);
    height: calc(100% - 2px);
    overflow: visible;
    fill: none;
    stroke-width: 2;
  }
  .track { stroke: var(--border); }
  /* The gap opens at the top and grows clockwise. */
  .arc {
    stroke: color-mix(in srgb, var(--primary) 60%, transparent);
    stroke-linecap: round;
    transition: stroke-dasharray 1s linear, stroke-dashoffset 1s linear;
  }

  .ripple {
    position: absolute;
    inset: 0;
    border: 1.5px solid var(--primary);
    border-radius: var(--radius);
    opacity: 0;
  }

  @media (prefers-reduced-motion: no-preference) {
    /* Turning on: the bell swings away as the moon rises. */
    .animate.on .bell { animation: bell-swing 360ms var(--ease-out); }
    .animate.on .moon { animation: moon-rise 420ms var(--ease-out) 240ms backwards; }
    .animate.on .star { animation: star-twinkle 360ms var(--ease-out) backwards; }
    .animate.on .star:nth-of-type(1) { animation-delay: 520ms; }
    .animate.on .star:nth-of-type(2) { animation-delay: 580ms; }
    .animate.on .star:nth-of-type(3) { animation-delay: 640ms; }
    .animate.on .ripple { animation: ring-out 500ms var(--ease-out) 120ms; }
    /* Turning off: the moon sets and the bell settles back. */
    .animate:not(.on) .moon { animation: moon-set 240ms var(--ease-out); }
    .animate:not(.on) .bell { animation: bell-settle 320ms var(--ease-out) 120ms backwards; }
    /* The last minute. The rise must be over before the breathing starts. */
    .on.ending .arc,
    .on.ending .moon { animation: breathe 1.6s ease-in-out infinite; }
  }
  @keyframes bell-swing {
    from { opacity: 1; transform: none; }
    30% { opacity: 1; transform: rotate(-14deg); }
    60% { opacity: 0.6; transform: rotate(10deg); }
    85% { transform: rotate(-6deg); }
    to { opacity: 0; transform: none; }
  }
  @keyframes moon-rise {
    from { opacity: 0; transform: translateY(4px) rotate(-30deg) scale(0.8); }
    to { opacity: 1; transform: none; }
  }
  @keyframes star-twinkle {
    from { opacity: 0; }
    40% { opacity: 1; }
    to { opacity: 0.4; }
  }
  @keyframes ring-out {
    from { opacity: 0.5; transform: scale(0.85); }
    to { opacity: 0; transform: scale(1.3); }
  }
  @keyframes moon-set {
    from { opacity: 1; transform: none; }
    to { opacity: 0; transform: translateY(4px); }
  }
  @keyframes bell-settle {
    from { opacity: 0; transform: rotate(8deg); }
    60% { opacity: 1; transform: rotate(-3deg); }
    to { opacity: 1; transform: none; }
  }
  @keyframes breathe { 50% { opacity: 0.6; } }

  /* One fades into the other. The arc still moves, because it tells the time. */
  @media (prefers-reduced-motion: reduce) {
    .bell, .moon { transition: opacity var(--duration) var(--ease-out); }
    .ripple { display: none; }
  }

  @media (forced-colors: active) {
    .moon { color: Highlight; }
    .star { background: Highlight; forced-color-adjust: none; }
    .track { stroke: GrayText; }
    .arc { stroke: Highlight; }
  }
</style>

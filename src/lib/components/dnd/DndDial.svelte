<script lang="ts">
  // A dial for how long Do not disturb lasts: a ring from 5 minutes to 12 hours,
  // turned by its knob, by a click on the ring or with the keyboard. The scale
  // and the pointer's arithmetic are in dndDial.ts. What it is for is up to
  // DndControls.svelte.
  import { onMount, untrack } from 'svelte';
  import RollingText from '$lib/components/shell/RollingText.svelte';
  import {
    crossed, follow, lengthParts, lengthWords, LONGEST, MARKS, markFrom, minutesAt, overshoot, positionAt, positionOf,
    SHORTEST, snap, stepFrom, STEPS,
  } from '$lib/dndDial';
  import { EASE_IN_OUT, EASE_OUT, easeInOut, easeOut, play, reducedMotion } from '$lib/motion';

  let { minutes, endless = false, live = false, until, size = 216, enter = false, pick }: {
    /** How long. While it counts down this isn't a whole step. */
    minutes: number;
    /** On with no end: a full ring. */
    endless?: boolean;
    /** It shows the time that is left, so it moves by itself. */
    live?: boolean;
    /** "until 3:45 PM" */
    until: string;
    size?: 216 | 176;
    /** Draw itself when it appears. */
    enter?: boolean;
    /** Someone turned it to this length. */
    pick: (minutes: number) => void;
  } = $props();

  const id = $props.id();
  const STROKE = 10;
  const KNOB = 13;
  /** How far beside the ring a press still counts. */
  const REACH = 18;
  /** A press on the ring, and a sweep to a chosen length, in milliseconds. */
  const JUMP = 180;
  const SWEEP = 360;

  let half = $derived(size / 2);
  let radius = $derived(half - 31);

  let dial: HTMLDivElement;
  let track: SVGCircleElement;
  let arc: SVGGElement;

  let target = $derived(endless ? 1 : positionOf(minutes));
  /** Where the arc ends, as drawn. */
  let place = $state(untrack(() => (enter && !reducedMotion() ? 0 : target)));
  /** How far the knob is pulled past an end, in pixels. */
  let give = $state(0);
  let dragging = $state(false);
  /** The number follows the knob while it sweeps to a chosen length. */
  let sweeping = $state(false);

  // A countdown rounds up, so it starts at the length that was chosen and the last minute is still one.
  let whole = $derived(live ? Math.ceil(minutes) : minutes);
  let parts = $derived(lengthParts(sweeping ? snap(minutesAt(place)) : whole));
  let spoken = $derived(endless ? `On, ${until}` : [lengthWords(whole), until].filter(Boolean).join(', '));

  type Glide = { from: number; to: number; started: number; duration: number; ease: (t: number) => number };
  let glide: Glide | null = null;
  let frame = 0;
  let spring = 0;

  function run(now: number) {
    if (!glide) return;
    const t = Math.min(1, Math.max(0, now - glide.started) / glide.duration);
    place = glide.from + (glide.to - glide.from) * glide.ease(t);
    if (t < 1) frame = requestAnimationFrame(run);
    else stop();
  }

  function stop() {
    cancelAnimationFrame(frame);
    glide = null;
    sweeping = false;
  }

  function move(to: number, duration: number, ease: Glide['ease'], delay = 0) {
    stop();
    if (duration === 0 || reducedMotion()) {
      place = to;
      return;
    }
    glide = { from: place, to, started: performance.now() + delay, duration, ease };
    frame = requestAnimationFrame(run);
  }

  /** How long the next move takes, when something here asked for it. */
  let travel: number | null = null;

  // The length is the parent's, so the knob follows it, whatever changed it.
  $effect(() => {
    const to = target;
    untrack(() => {
      const duration = travel;
      travel = null;
      if (duration !== null) {
        move(to, duration, duration === SWEEP ? easeInOut : easeOut);
        sweeping = glide !== null && duration === SWEEP;
      } else if (glide && (dragging || Math.abs(to - glide.to) < 0.02)) {
        // A move on its way keeps going, towards the pointer or the time that passed.
        glide.to = to;
      } else if (dragging || Math.abs(to - place) < 0.02) {
        stop();
        place = to;
      } else {
        move(to, SWEEP, easeInOut);
      }
    });
  });

  // The labelled ticks that the length passes light up for a moment.
  let before = untrack(() => whole);
  $effect(() => {
    const after = whole;
    if (!untrack(() => live)) {
      for (const mark of crossed(before, after)) {
        dial.querySelector(`[data-mark='${mark}']`)?.animate(
          [{ color: 'var(--foreground)' }, { color: 'var(--foreground)', offset: 0.5 }, {}],
          { duration: 220 },
        );
      }
    }
    before = after;
  });

  onMount(() => {
    if (enter && !reducedMotion()) appear();
    return () => {
      stop();
      cancelAnimationFrame(spring);
    };
  });

  /** The ring draws itself, the knob rides to its place, and the ticks follow round the clock. */
  function appear() {
    play(track, [{ strokeDasharray: '1 1', strokeDashoffset: 1 }, { strokeDasharray: '1 1', strokeDashoffset: 0 }], 420, EASE_IN_OUT);
    place = 0;
    move(target, 520, easeInOut, 420);
    dial.querySelectorAll('[data-tick]').forEach((tick, index) => {
      tick.animate([{ opacity: 0 }, {}], { duration: 160, delay: 120 + index * 12, easing: EASE_OUT, fill: 'backwards' });
    });
  }

  /** Turns the knob to a length with a sweep. */
  export function turnTo(length: number) {
    change(length, SWEEP);
  }

  /** The arc lights up as Do not disturb turns on. */
  export function flash() {
    play(arc, [{ filter: 'brightness(1)' }, { filter: 'brightness(1.3)' }, { filter: 'brightness(1)' }], 200);
  }

  export function focus() {
    dial.focus({ preventScroll: true });
  }

  function change(length: number, duration: number | null = null) {
    if (!live && length === minutes) return;
    travel = duration;
    pick(length);
  }

  /** Where the pointer has pulled the knob, which may be past an end. */
  let pull = 0;
  /** Where the pointer was last, and where the knob was when it was taken. */
  let pointer = 0;
  let held = 0;
  let moved = false;

  function locate(event: PointerEvent) {
    const { left, top, width } = dial.getBoundingClientRect();
    const scale = size / width;
    return { x: (event.clientX - left) * scale - half, y: (event.clientY - top) * scale - half };
  }

  function press(event: PointerEvent) {
    if (event.button !== 0 || !event.isPrimary) return;
    const { x, y } = locate(event);
    if (Math.abs(Math.hypot(x, y) - radius) > REACH) return;
    focus();
    dial.setPointerCapture(event.pointerId);
    cancelAnimationFrame(spring);
    give = 0;
    dragging = true;
    pointer = positionAt(x, y);
    // Taking the knob doesn't move it. Anywhere else on the ring, it comes to the pointer.
    moved = Math.hypot(x - knob.x, y - knob.y) > KNOB + 4;
    pull = held = moved ? pointer : place;
    if (moved) change(snap(minutesAt(pull)), JUMP);
    else stop();
  }

  function drag(event: PointerEvent) {
    if (!dragging) return;
    const { x, y } = locate(event);
    const next = positionAt(x, y);
    pull = follow(pull, pointer, next);
    pointer = next;
    // A hand that trembles on the knob hasn't chosen anything.
    if (!moved && Math.abs(pull - held) < 0.006) return;
    moved = true;
    if (!reducedMotion()) give = overshoot(pull);
    change(snap(minutesAt(pull)));
  }

  function release() {
    if (!dragging) return;
    dragging = false;
    const from = give;
    if (!from) return;
    const started = performance.now();
    const back = (now: number) => {
      const t = Math.min(1, Math.max(0, now - started) / 200);
      give = from * (1 - easeOut(t));
      if (t < 1) spring = requestAnimationFrame(back);
    };
    spring = requestAnimationFrame(back);
  }

  function next(key: string): number | undefined {
    const from = endless ? LONGEST : whole;
    switch (key) {
      case 'ArrowRight':
      case 'ArrowUp': return stepFrom(from, 1);
      case 'ArrowLeft':
      case 'ArrowDown': return stepFrom(from, -1);
      case 'PageUp': return markFrom(from, 1);
      case 'PageDown': return markFrom(from, -1);
      case 'Home': return SHORTEST;
      case 'End': return LONGEST;
    }
  }

  function keydown(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const length = next(event.key);
    if (length === undefined) return;
    event.preventDefault();
    if (!dragging) change(length, event.key.startsWith('Arrow') ? 0 : JUMP);
  }

  /** A point at a place on the ring, `out` pixels from its middle. */
  function point(position: number, out: number) {
    const angle = position * 2 * Math.PI;
    return { x: Math.sin(angle) * out, y: -Math.cos(angle) * out };
  }

  let knob = $derived(point(place + give / (2 * Math.PI * radius), radius));

  // Each tick, and a label just far enough out to clear it at any angle.
  let ticks = $derived(STEPS.map((step) => {
    const position = positionOf(step);
    const label = MARKS.find((mark) => mark.minutes === step)?.label;
    const { x, y } = point(position, 1);
    const halfWidth = label ? [...label].reduce((sum, letter) => sum + (letter === 'm' ? 10 : 6.6), 0) / 2 : 0;
    return {
      step,
      label,
      inner: point(position, radius + 9),
      outer: point(position, radius + (label ? 14 : 11.5)),
      text: point(position, radius + 16 + halfWidth * Math.abs(x) + 5 * Math.abs(y)),
    };
  }));

  // The gradient runs along the ring, with a path for each half of it.
  let right = $derived(`M 0 ${-radius} A ${radius} ${radius} 0 0 1 0 ${radius}`);
  let left = $derived(`M 0 ${radius} A ${radius} ${radius} 0 0 1 0 ${-radius}`);
  const dash = (part: number) => `${part.toFixed(4)} 2`;
</script>

<div
  class="dial"
  class:compact={size === 176}
  class:dragging
  bind:this={dial}
  role="slider"
  tabindex="0"
  aria-label="How long"
  aria-valuemin={SHORTEST}
  aria-valuemax={LONGEST}
  aria-valuenow={endless ? LONGEST : Math.min(LONGEST, Math.max(SHORTEST, whole))}
  aria-valuetext={spoken}
  onpointerdown={press}
  onpointermove={drag}
  onpointerup={release}
  onpointercancel={release}
  onlostpointercapture={release}
  onkeydown={keydown}
>
  <svg viewBox={`${-half} ${-half} ${size} ${size}`} width={size} height={size} focusable="false" aria-hidden="true">
    <defs>
      <linearGradient id={`${id}-right`} gradientUnits="userSpaceOnUse" x1="0" y1={-radius} x2="0" y2={radius}>
        <stop class="start" offset="0" />
        <stop class="middle" offset="1" />
      </linearGradient>
      <linearGradient id={`${id}-left`} gradientUnits="userSpaceOnUse" x1="0" y1={radius} x2="0" y2={-radius}>
        <stop class="middle" offset="0" />
        <stop class="end" offset="1" />
      </linearGradient>
    </defs>

    <circle class="track" bind:this={track} r={radius} pathLength="1" stroke-width={STROKE} transform="rotate(-90)" />

    {#each ticks as { step, label, inner, outer, text } (step)}
      <g class="tick" data-tick data-mark={label ? step : undefined}>
        <line x1={inner.x} y1={inner.y} x2={outer.x} y2={outer.y} />
        {#if label}
          <text x={text.x} y={text.y} text-anchor="middle" dominant-baseline="central">{label}</text>
        {/if}
      </g>
    {/each}

    <g class="arc" bind:this={arc}>
      {#if place > 0.5}
        <path d={left} pathLength="1" stroke-width={STROKE} stroke={`url(#${id}-left)`} stroke-dasharray={dash(place * 2 - 1)} />
      {/if}
      <path d={right} pathLength="1" stroke-width={STROKE} stroke={`url(#${id}-right)`} stroke-dasharray={dash(Math.min(1, place * 2))} />
    </g>

    <g transform={`translate(${knob.x} ${knob.y})`}>
      <circle class="focus" r={KNOB + 4} />
      <circle class="knob" r={KNOB - 1} />
    </g>
  </svg>

  <div class="centre" aria-hidden="true">
    <p class="length">
      {#if endless}
        <span class="number">On</span>
      {:else}
        {#each parts as { value, unit } (unit)}
          <span><span class="number"><RollingText text={String(value)} /></span> {unit}</span>
        {/each}
      {/if}
    </p>
    <p class="until">{until}</p>
  </div>
</div>

<style>
  .dial {
    position: relative;
    flex: none;
    width: 216px;
    height: 216px;
    cursor: default;
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
  }
  .dial.compact { width: 176px; height: 176px; }
  /* The knob has a ring of its own. */
  .dial:focus-visible { outline: none; }
  svg { display: block; overflow: visible; }

  .track { fill: none; stroke: var(--border); }
  .arc path { fill: none; stroke-linecap: round; }
  .start { stop-color: var(--primary); }
  .middle { stop-color: color-mix(in srgb, var(--primary) 87.5%, var(--accent)); }
  .end { stop-color: color-mix(in srgb, var(--primary) 75%, var(--accent)); }

  .tick { color: color-mix(in srgb, var(--muted-foreground) 45%, transparent); }
  .tick[data-mark] { color: var(--muted-foreground); }
  line { stroke: currentColor; stroke-width: 1; stroke-linecap: round; }
  [data-mark] line { stroke-width: 1.5; }
  text { fill: currentColor; font-size: var(--text-caption); font-variant-numeric: tabular-nums; }

  .knob {
    fill: var(--card);
    stroke: var(--primary);
    stroke-width: 2;
    filter: drop-shadow(0 1px 2px color-mix(in srgb, black 32%, transparent));
    transition: transform var(--duration-fast) var(--ease-out);
  }
  .dragging .knob { transform: scale(1.15); }
  .focus { fill: none; stroke: var(--ring); stroke-width: 2; opacity: 0; }
  .dial:focus-visible .focus { opacity: 1; }

  .centre {
    position: absolute;
    inset: 0;
    display: grid;
    align-content: center;
    justify-items: center;
    pointer-events: none;
  }
  p { margin: 0; white-space: nowrap; }
  .length {
    display: flex;
    gap: 5px;
    color: var(--foreground);
    font-family: var(--font-display);
    font-size: var(--text-body);
    font-weight: 600;
    line-height: 1.2;
  }
  .number { font-size: var(--text-title); letter-spacing: -0.02em; }
  .until {
    min-height: 1.45em;
    color: var(--muted-foreground);
    font-size: var(--text-caption);
    font-variant-numeric: tabular-nums;
  }
  .compact .length { gap: 4px; font-size: var(--text-caption); }
  .compact .number { font-size: var(--text-wordmark); }

  @media (prefers-reduced-motion: reduce) {
    .dragging .knob { transform: none; }
  }

  @media (forced-colors: active) {
    .track { stroke: GrayText; }
    .arc path { stroke: Highlight; }
    .knob { fill: Canvas; stroke: Highlight; filter: none; }
    .focus { stroke: CanvasText; }
    .tick, .tick[data-mark], .length, .until { color: CanvasText; }
  }
</style>

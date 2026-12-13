<script lang="ts">
  // A button for something that can't be undone. It acts only after being held
  // for 1.5 s, with the pointer or with Space or Enter. A fill sweeps across
  // while it is held and drains back if it is let go early.
  let { text, label, onhold }: {
    text: string;
    /** The full accessible name, which says that it must be held. */
    label: string;
    onhold: () => void;
  } = $props();

  /** Matches the .holding transition below. */
  const HOLD = 1500;

  let holding = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function start() {
    if (holding) return;
    holding = true;
    timer = setTimeout(() => {
      holding = false;
      onhold();
    }, HOLD);
  }

  function release() {
    clearTimeout(timer);
    holding = false;
  }

  function keydown(event: KeyboardEvent) {
    if (event.key !== ' ' && event.key !== 'Enter') return;
    event.preventDefault();
    if (!event.repeat) start();
  }

  function keyup(event: KeyboardEvent) {
    if (event.key === ' ' || event.key === 'Enter') release();
  }

  $effect(() => () => clearTimeout(timer));
</script>

<!-- Leaving the button, losing focus or switching apps all count as letting go. -->
<svelte:window onblur={release} />

<button
  type="button"
  class="hold"
  class:holding
  aria-label={label}
  onpointerdown={(event) => { if (event.button === 0) start(); }}
  onpointerup={release}
  onpointerleave={release}
  onpointercancel={release}
  onkeydown={keydown}
  onkeyup={keyup}
  onblur={release}
  oncontextmenu={(event) => event.preventDefault()}
>
  <span>{text}</span>
  <span class="fill" aria-hidden="true">{text}</span>
</button>

<style>
  .hold {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    height: 40px;
    padding: 0 16px;
    overflow: hidden;
    border: 1px solid color-mix(in srgb, var(--destructive) 45%, transparent);
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--destructive) 10%, transparent);
    color: var(--destructive);
    font: inherit;
    font-weight: 600;
    cursor: default;
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
  }
  /* The same label on the solid colour, uncovered from left to right. */
  .fill {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: var(--destructive);
    color: var(--background);
    clip-path: inset(0 100% 0 0);
    transition: clip-path 200ms var(--ease-out);
  }
  .holding .fill {
    clip-path: inset(0 0 0 0);
    transition: clip-path 1500ms linear;
  }

  @media (prefers-reduced-motion: reduce) {
    .fill {
      clip-path: none;
      opacity: 0;
      transition: opacity 200ms var(--ease-out);
    }
    .holding .fill {
      clip-path: none;
      opacity: 1;
      transition: opacity 1500ms linear;
    }
  }
  @media (forced-colors: active) {
    .hold { border-color: ButtonBorder; }
    .fill { background: Highlight; color: HighlightText; forced-color-adjust: none; }
  }
</style>

<script lang="ts">
  // The four dots of a PIN. Each fills from its centre as a digit is typed.
  import { PIN_LENGTH } from '$lib/pin';

  let { count, effect = 'idle', compact = false }: {
    count: number;
    /** error: shake in red. success: the dots run together and dissolve. */
    effect?: 'idle' | 'error' | 'success';
    compact?: boolean;
  } = $props();
</script>

<div class="dots" class:compact data-effect={effect} role="img" aria-label={`${count} of ${PIN_LENGTH} digits entered`}>
  {#each { length: PIN_LENGTH }, index}
    <span class="dot" class:filled={index < count}><span class="ring"></span><span class="fill"></span></span>
  {/each}
</div>

<style>
  .dots {
    --dot: 14px;
    --gap: 18px;
    /* From one dot's centre to the next. */
    --step: calc(var(--dot) + var(--gap));
    display: flex;
    justify-content: center;
    gap: var(--gap);
  }
  .compact { --dot: 12px; --gap: 14px; }
  .dot {
    position: relative;
    width: var(--dot);
    height: var(--dot);
  }
  .ring, .fill {
    position: absolute;
    inset: 0;
    border-radius: 50%;
  }
  .ring {
    border: 1.5px solid var(--muted-foreground);
    transition: opacity 220ms var(--ease-out);
  }
  .fill {
    background: var(--primary);
    opacity: 0;
    transform: scale(0.4);
    /* Taking a digit away is quicker than typing one. */
    transition:
      opacity 140ms var(--ease-out),
      transform 140ms var(--ease-out),
      background-color var(--duration-fast) ease;
  }
  .filled .ring { opacity: 0; }
  .filled .fill {
    opacity: 1;
    transform: none;
    animation: dot-in 220ms var(--ease-out);
    /* A transition here would hide the first part of the animation. */
    transition: background-color var(--duration-fast) ease;
  }
  @keyframes dot-in {
    from { opacity: 0; transform: scale(0.4); }
    55% { opacity: 1; transform: scale(1.15); }
    to { transform: none; }
  }

  [data-effect='error'] { animation: pin-shake 420ms var(--ease-out); }
  [data-effect='error'] .ring { border-color: var(--destructive); }
  [data-effect='error'] .fill { background: var(--destructive); }
  @keyframes pin-shake {
    0%, 100% { transform: none; }
    16% { transform: translateX(-10px); }
    33% { transform: translateX(8px); }
    50% { transform: translateX(-6px); }
    67% { transform: translateX(4px); }
    84% { transform: translateX(-2px); }
  }

  /* The dots slide into one, which then opens out and fades as the ripple leaves the mark. */
  [data-effect='success'] { animation: pin-dissolve 240ms var(--ease-out) 260ms both; }
  [data-effect='success'] .dot { animation: dot-merge 260ms var(--ease-in-out) both; }
  .dot:nth-child(1) { --shift: calc(var(--step) * 1.5); }
  .dot:nth-child(2) { --shift: calc(var(--step) * 0.5); }
  .dot:nth-child(3) { --shift: calc(var(--step) * -0.5); }
  .dot:nth-child(4) { --shift: calc(var(--step) * -1.5); }
  @keyframes dot-merge { to { transform: translateX(var(--shift)); } }
  @keyframes pin-dissolve { to { opacity: 0; transform: scale(2.4); } }

  /* Colour and opacity only. */
  @media (prefers-reduced-motion: reduce) {
    .fill { transform: none; }
    .filled .fill,
    [data-effect='error'],
    [data-effect='success'],
    [data-effect='success'] .dot { animation: none; }
  }

  @media (forced-colors: active) {
    .ring, [data-effect='error'] .ring { border-color: CanvasText; }
    .fill, [data-effect='error'] .fill { background: Highlight; forced-color-adjust: none; }
  }
</style>

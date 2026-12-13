<script lang="ts">
  // The keypad. It only reports keys; whoever draws it keeps the digits.
  import DeleteIcon from '@lucide/svelte/icons/delete';

  let { press, erase, disabled = false, compact = false, intro = false }: {
    press: (digit: string) => void;
    erase: () => void;
    disabled?: boolean;
    compact?: boolean;
    /** Plays the first entrance, row by row. */
    intro?: boolean;
  } = $props();

  const ERASE = 'erase';
  const ROWS = [['1', '2', '3'], ['4', '5', '6'], ['7', '8', '9'], ['', '0', ERASE]];

  // Counts presses per key, so each one draws a new wash even mid-fade.
  let washes = $state<Record<string, number>>({});

  /** Lights a key, for a digit clicked or typed. */
  export function flash(key: string) {
    washes[key] = (washes[key] ?? 0) + 1;
  }

  export function flashErase() {
    flash(ERASE);
  }

  function tap(key: string) {
    if (key === ERASE) erase();
    else press(key);
  }
</script>

<div class="pad" class:compact class:intro role="group" aria-label="Keypad">
  {#each ROWS as row, index (index)}
    {#each row as key (key)}
      {#if key}
        <button
          type="button"
          class="key"
          data-row={index}
          {disabled}
          aria-label={key === ERASE ? 'Delete' : key}
          onclick={() => tap(key)}
        >
          {#key washes[key]}
            {#if washes[key]}<span class="wash" aria-hidden="true"></span>{/if}
          {/key}
          {#if key === ERASE}
            <DeleteIcon size={compact ? 18 : 22} strokeWidth={1.5} aria-hidden="true" />
          {:else}
            {key}
          {/if}
        </button>
      {:else}
        <span aria-hidden="true"></span>
      {/if}
    {/each}
  {/each}
</div>

<style>
  .pad {
    --key: var(--pin-key, 64px);
    display: grid;
    grid-template-columns: repeat(3, var(--key));
    justify-content: center;
    gap: var(--pin-gap, 12px) calc(var(--pin-gap, 12px) + 8px);
  }
  .compact { --key: 44px; gap: 6px 14px; }
  .key {
    position: relative;
    display: grid;
    place-items: center;
    width: var(--key);
    height: var(--key);
    padding: 0;
    overflow: hidden;
    /* A little stronger than --border, which disappears against the glow. */
    border: 1px solid color-mix(in srgb, var(--foreground) 14%, transparent);
    border-radius: 50%;
    background: transparent;
    color: var(--foreground);
    font-family: var(--font-display);
    font-size: var(--text-display);
    font-variant-numeric: tabular-nums;
    font-weight: 300;
    line-height: 1;
    cursor: default;
    user-select: none;
    -webkit-user-select: none;
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      opacity var(--duration) var(--ease-out),
      transform var(--duration-fast) var(--ease-out);
  }
  .compact .key { font-size: var(--text-wordmark); }
  @media (hover: hover) and (pointer: fine) {
    .key:hover:not(:disabled) { background: var(--accent); border-color: var(--selected-border); }
  }
  .key:active:not(:disabled) { transform: scale(0.94); }
  .key:disabled { opacity: 0.4; }
  .wash {
    position: absolute;
    inset: 0;
    background: var(--primary);
    opacity: 0;
    pointer-events: none;
    animation: key-wash 300ms var(--ease-out);
  }
  @keyframes key-wash { from { opacity: 0.28; } to { opacity: 0; } }

  .intro .key { animation: key-in 280ms var(--ease-out) both; }
  .intro .key[data-row='0'] { animation-delay: 200ms; }
  .intro .key[data-row='1'] { animation-delay: 240ms; }
  .intro .key[data-row='2'] { animation-delay: 280ms; }
  .intro .key[data-row='3'] { animation-delay: 320ms; }
  /* No end state, so a disabled key settles at its own opacity. */
  @keyframes key-in { from { opacity: 0; transform: translateY(8px); } }

  @media (prefers-reduced-motion: reduce) {
    .key:active:not(:disabled) { transform: none; }
    @keyframes key-in { from { opacity: 0; } }
  }
  @media (forced-colors: active) {
    .key { border-color: ButtonBorder; color: ButtonText; }
    .key:disabled { color: GrayText; opacity: 1; }
    .wash { background: Highlight; }
  }
</style>

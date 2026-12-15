<script lang="ts">
  // Lucide's Coffee, drawn here so that each wisp of steam can move on its own.
  // It holds still until something around it sets --steam to steam-drift. Then
  // the steam drifts up once.
  let { size }: { size: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
  stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path class="steam" d="M6 2v2" />
  <path class="steam second" d="M10 2v2" />
  <path class="steam third" d="M14 2v2" />
  <path d="M16 8a1 1 0 0 1 1 1v8a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4V9a1 1 0 0 1 1-1h14a4 4 0 1 1 0 8h-1" />
</svg>

<style>
  svg { display: block; overflow: visible; }
  @media (prefers-reduced-motion: no-preference) {
    .steam {
      animation: var(--steam, none) var(--steam-time, 280ms) var(--ease-out) var(--steam-wait, 0ms) backwards;
    }
    .second { animation-delay: calc(var(--steam-wait, 0ms) + 40ms); }
    .third { animation-delay: calc(var(--steam-wait, 0ms) + 80ms); }
  }
  /* In the cup's own units: about 1.5 px as it is drawn. */
  @keyframes -global-steam-drift {
    from { opacity: 0; transform: translateY(1px); }
    55% { opacity: 1; transform: translateY(-2.2px); animation-timing-function: var(--ease-in-out); }
    to { opacity: 1; transform: none; }
  }
</style>

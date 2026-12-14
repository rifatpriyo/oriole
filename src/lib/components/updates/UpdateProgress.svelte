<script lang="ts">
  // How far the download is. The popup and About both show it.
  import { megabytes } from '$lib/updateProgress';
  import { updates } from '$lib/updates.svelte';

  let total = $derived(updates.progress.total);
</script>

{#if total}
  <progress aria-label="Update download" aria-valuetext={megabytes(updates.progress.downloaded, total)}
    value={updates.progress.downloaded} max={total}></progress>
{:else}
  <!-- GitHub didn't say how large it is, so the bar only shows that something is happening. -->
  <div class="unknown" role="progressbar" aria-label="Update download"></div>
{/if}

<style>
  progress, .unknown {
    display: block;
    width: 100%;
    height: 4px;
    overflow: hidden;
    appearance: none;
    border: 0;
    border-radius: 2px;
    background: var(--border);
  }
  progress::-webkit-progress-bar { background: transparent; }
  progress::-webkit-progress-value {
    border-radius: 2px;
    background: var(--primary);
    /* Rust reports ten times a second at most. This fills the gaps. */
    transition: width 100ms var(--ease-in-out);
  }
  .unknown { position: relative; }
  .unknown::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: var(--primary);
    opacity: 0.5;
  }
  @media (prefers-reduced-motion: no-preference) {
    .unknown::after {
      width: 40%;
      opacity: 1;
      animation: shimmer 1.4s var(--ease-in-out) infinite;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    progress::-webkit-progress-value { transition: none; }
  }
  @keyframes shimmer {
    from { transform: translateX(-100%); }
    to { transform: translateX(250%); }
  }

  @media (forced-colors: active) {
    progress, .unknown { forced-color-adjust: none; outline: 1px solid CanvasText; background: Canvas; }
    progress::-webkit-progress-value, .unknown::after { background: Highlight; }
  }
</style>

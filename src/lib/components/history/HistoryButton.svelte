<script lang="ts">
  // The title bar's history button. It looks like the caption buttons beside
  // it, but belongs to oriole, so a short line stands between them.
  import MessagesSquareIcon from '@lucide/svelte/icons/messages-square';
  import RollingText from '$lib/components/shell/RollingText.svelte';
  import { badgeText, buttonLabel } from '$lib/history';
  import { history } from '$lib/history.svelte';
  import { tooltip } from '$lib/nativeTooltip';

  let { disabled = false }: { disabled?: boolean } = $props();

  let button: HTMLButtonElement | undefined = $state();
  // The panel shows what is new, so the count would only repeat it.
  let badge = $derived(history.open ? '' : badgeText(history.unseen));

  // What happened before the button appeared is not news.
  const before = history.moved.count;

  $effect(() => {
    if (!history.wantsButton || !button) return;
    button.focus();
    history.wantsButton = false;
  });
</script>

<button
  bind:this={button}
  type="button"
  {disabled}
  aria-label={buttonLabel(history.open ? 0 : history.unseen)}
  aria-expanded={history.open}
  aria-controls={history.open ? 'history-panel' : undefined}
  use:tooltip={'Notification history'}
  onclick={() => (history.open ? history.close() : history.show())}
>
  <span class="icon" aria-hidden="true">
    {#key history.moved.count}
      <span class="picture {history.moved.count === before ? '' : history.moved.how}">
        <MessagesSquareIcon size={16} strokeWidth={2} />
      </span>
    {/key}
    {#if badge}<span class="badge"><RollingText text={badge} /></span>{/if}
  </span>
</button>
<span class="divider" aria-hidden="true"></span>

<style>
  button {
    display: grid;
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
  button[aria-expanded='true'] { background: var(--selected); }
  button:active { background: var(--selected); }
  button:focus-visible { outline: 2px solid var(--ring); outline-offset: -2px; }

  .divider {
    align-self: center;
    flex: none;
    width: 1px;
    height: 16px;
    margin-inline: 6px;
    background: var(--border);
  }

  .icon { position: relative; display: grid; }
  /* It swings from the front bubble's tail. */
  .picture { display: grid; transform-origin: 10% 64%; }
  .badge {
    position: absolute;
    top: -9px;
    left: 9px;
    min-width: 16px;
    height: 16px;
    padding-inline: 4px;
    border-radius: 999px;
    background: var(--primary);
    box-shadow: 0 0 0 1.5px var(--rail);
    color: var(--primary-foreground);
    font-size: var(--text-badge);
    font-weight: 700;
    line-height: 16px;
    text-align: center;
  }

  @media (prefers-reduced-motion: no-preference) {
    .badge { animation: badge-pop 260ms var(--ease-out); }
    .picture.swing { animation: icon-swing 320ms var(--ease-out); }
    .picture.lift { animation: icon-lift 300ms var(--ease-out); }
  }
  @media (prefers-reduced-motion: reduce) {
    .badge { animation: badge-fade var(--duration) var(--ease-out); }
  }
  @keyframes badge-pop {
    from { opacity: 0; transform: scale(0.6); }
    60% { opacity: 1; transform: scale(1.1); }
    to { transform: none; }
  }
  @keyframes badge-fade {
    from { opacity: 0; }
  }
  @keyframes icon-swing {
    40% { transform: rotate(6deg); }
  }
  /* Up, and then back to where it was. */
  @keyframes icon-lift {
    45% { transform: translateY(-2px); animation-timing-function: var(--ease-in-out); }
  }

  @media (forced-colors: active) {
    button { color: ButtonText; }
    button:hover, button[aria-expanded='true'] { background: Highlight; color: HighlightText; forced-color-adjust: none; }
    .divider { background: CanvasText; }
    .badge { background: Highlight; color: HighlightText; forced-color-adjust: none; }
  }
</style>

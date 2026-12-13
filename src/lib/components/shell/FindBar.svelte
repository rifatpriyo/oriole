<script lang="ts">
  // The find bar: a strip above the open service's page. It takes its height
  // from the content area, because nothing here can float over a native page.
  // The browser engine draws the highlights.
  import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
  import ChevronUpIcon from '@lucide/svelte/icons/chevron-up';
  import SearchIcon from '@lucide/svelte/icons/search';
  import SlidersIcon from '@lucide/svelte/icons/sliders-horizontal';
  import WholeWordIcon from '@lucide/svelte/icons/whole-word';
  import XIcon from '@lucide/svelte/icons/x';
  import { untrack } from 'svelte';
  import { fade } from 'svelte/transition';
  import { countSpoken, countText, findKey } from '$lib/find';
  import { find } from '$lib/find.svelte';
  import { easeOut, play } from '$lib/motion';
  import { tooltip } from '$lib/nativeTooltip';
  import { serviceIcon, type Service } from '$lib/shell';
  import RollingText from './RollingText.svelte';

  let { service, loading }: {
    service: Service;
    /** It is opening for the first time, so there is no page to search yet. */
    loading: boolean;
  } = $props();

  let field: HTMLElement | undefined = $state();
  let input: HTMLInputElement | undefined = $state();
  let up: HTMLElement | undefined = $state();
  let down: HTMLElement | undefined = $state();
  /** In a narrow bar the two options stay folded behind one button. */
  let expanded = $state(false);

  let message = $derived(find.error || (loading || find.waiting ? `Waiting for ${service.name} to load…` : ''));
  let count = $derived(find.term && find.matches !== null ? countText(find.matches, find.active) : '');
  let stuck = $derived(!find.matches);

  $effect(() => {
    if (!find.wantsFocus || !input) return;
    input.focus();
    input.select();
    find.wantsFocus = false;
  });

  // Nothing found any more: one soft nudge.
  let nudged = find.misses;
  $effect(() => {
    if (find.misses === nudged) return;
    nudged = find.misses;
    play(field, [0, -4, 3, -2, 0].map((x) => ({ transform: `translateX(${x}px)` })), 260);
  });

  // The chevron leans the way the search went.
  let stepped = find.step.count;
  $effect(() => {
    const { count, forward } = find.step;
    if (count === stepped) return;
    stepped = count;
    untrack(() => play(
      forward ? down : up,
      [{ transform: 'none' }, { transform: `translateY(${forward ? 2 : -2}px)` }, { transform: 'none' }],
      140,
    ));
  });

  // Spoken once the numbers have settled, so typing doesn't chatter.
  let spoken = $state('');
  $effect(() => {
    const next = message || (count && find.matches !== null ? countSpoken(find.matches, find.active) : '');
    const timer = setTimeout(() => (spoken = next), 600);
    return () => clearTimeout(timer);
  });

  function keydown(event: KeyboardEvent) {
    if (event.key !== 'Enter' || event.isComposing) return;
    const action = findKey(event, true);
    if (!action) return;
    event.preventDefault();
    find.go(action === 'next');
  }
</script>

<div class="bar" role="search" aria-label="Find in page" out:fade={{ duration: 120, easing: easeOut }}>
  <span class="step service">
    {#key service.id}
      <img src={serviceIcon(service.id)} width="16" height="16" alt={service.name} transition:fade={{ duration: 120 }} />
    {/key}
  </span>

  <div class="step field" bind:this={field}>
    <span class="glass" aria-hidden="true"><SearchIcon size={16} strokeWidth={2} /></span>
    <span class="text">
      {#if !find.term}
        {#key service.id}
          <span class="placeholder" aria-hidden="true" transition:fade={{ duration: 120 }}>Find in {service.name}</span>
        {/key}
      {/if}
      <input
        bind:this={input}
        type="text"
        maxlength="200"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
        aria-label="Find in {service.name}"
        value={find.term}
        oninput={(event) => find.type(event.currentTarget.value)}
        onkeydown={keydown}
      />
    </span>
    {#if find.step.count}
      {#key find.step.count}<span class="flash" aria-hidden="true"></span>{/key}
    {/if}
  </div>

  <span class="step count">
    {#if message}
      <span class="message" class:failed={find.error} title={message} in:fade={{ duration: 120 }}>{message}</span>
    {:else if count && find.matches === 0}
      <span class="none" in:fade={{ duration: 120 }}>{count}</span>
    {:else if count}
      <RollingText text={count} />
    {/if}
  </span>
  <span class="sr-only" aria-live="polite">{spoken}</span>

  <span class="step toggles" class:expanded>
    <button
      type="button"
      class="tool case"
      aria-label="Match case"
      aria-pressed={find.matchCase}
      use:tooltip={'Match case'}
      onclick={() => find.toggle('matchCase')}
    >Aa</button>
    <button
      type="button"
      class="tool"
      aria-label="Whole word"
      aria-pressed={find.wholeWord}
      use:tooltip={'Whole word'}
      onclick={() => find.toggle('wholeWord')}
    ><WholeWordIcon size={16} strokeWidth={2} aria-hidden="true" /></button>
  </span>
  <span class="step fold">
    <button
      type="button"
      class="tool"
      class:on={find.matchCase || find.wholeWord}
      aria-label="Search options"
      aria-expanded={expanded}
      use:tooltip={'Search options'}
      onclick={() => (expanded = !expanded)}
    ><SlidersIcon size={16} strokeWidth={2} aria-hidden="true" /></button>
  </span>

  <span class="step moves">
    <button
      type="button"
      class="tool"
      aria-label="Previous match, Shift+Enter"
      disabled={stuck}
      use:tooltip={'Previous match (Shift+Enter)'}
      onclick={() => find.go(false)}
    ><span class="chevron" bind:this={up}><ChevronUpIcon size={16} strokeWidth={2} aria-hidden="true" /></span></button>
    <button
      type="button"
      class="tool"
      aria-label="Next match, Enter"
      disabled={stuck}
      use:tooltip={'Next match (Enter)'}
      onclick={() => find.go(true)}
    ><span class="chevron" bind:this={down}><ChevronDownIcon size={16} strokeWidth={2} aria-hidden="true" /></span></button>
  </span>

  <span class="step close">
    <button type="button" class="tool" aria-label="Close, Esc" use:tooltip={'Close (Esc)'} onclick={() => find.close()}>
      <XIcon size={16} strokeWidth={2} aria-hidden="true" />
    </button>
  </span>
</div>

<style>
  .bar {
    position: relative;
    display: flex;
    grid-area: 1 / 1;
    align-items: center;
    gap: 8px;
    min-width: 0;
    height: 44px;
    padding-inline: 12px 8px;
    background: var(--card);
    container-type: inline-size;
  }
  @media (max-height: 599px) {
    .bar { height: 40px; }
  }
  /* The edge under the strip. It sits inside the height, so the page starts right below it. */
  .bar::after {
    content: '';
    position: absolute;
    inset: auto 0 0;
    height: 1px;
    background: var(--border);
    animation: edge-draw 240ms var(--ease-in-out);
  }
  .step { animation: step-in var(--duration) var(--ease-out) backwards; }
  .step:nth-child(2) { animation-delay: 24ms; }
  .step:nth-child(3) { animation-delay: 48ms; }
  .step:nth-child(5),
  .step:nth-child(6) { animation-delay: 72ms; }
  .step:nth-child(7) { animation-delay: 96ms; }
  .step:nth-child(8) { animation-delay: 120ms; }

  .service { display: grid; flex: none; }
  .service img { grid-area: 1 / 1; }

  .field {
    position: relative;
    display: flex;
    flex: 1 1 260px;
    align-items: center;
    gap: 8px;
    min-width: 160px;
    max-width: 420px;
    height: 30px;
    padding-inline: 10px;
    border: 1px solid var(--input);
    border-radius: 8px;
    background: var(--background);
  }
  .field:focus-within { outline: 2px solid var(--ring); outline-offset: -1px; }
  .glass {
    display: grid;
    flex: none;
    color: var(--muted-foreground);
    animation: glass-tilt 220ms var(--ease-out) 60ms;
  }
  .text { display: grid; flex: 1; min-width: 0; }
  .text > * { grid-area: 1 / 1; }
  .placeholder {
    overflow: hidden;
    color: var(--muted-foreground);
    font-size: var(--text-body);
    line-height: 28px;
    text-overflow: ellipsis;
    white-space: nowrap;
    pointer-events: none;
  }
  input {
    width: 100%;
    min-width: 0;
    height: 28px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--foreground);
    font: inherit;
    font-size: var(--text-body);
  }
  /* The field around it carries the ring. */
  input:focus-visible { outline: none; }
  .flash {
    position: absolute;
    inset: -1px;
    border: 1px solid var(--primary);
    border-radius: inherit;
    opacity: 0;
    pointer-events: none;
    animation: field-flash 200ms var(--ease-out);
  }

  .count {
    flex: 0 1 auto;
    min-width: 0;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    white-space: nowrap;
  }
  .none { color: color-mix(in srgb, var(--destructive) 80%, transparent); }
  /* Plain words need more room than a number, so they may take two lines. */
  .message {
    display: -webkit-box;
    overflow: hidden;
    font-size: var(--text-caption);
    line-height: 1.25;
    white-space: normal;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  .message.failed { color: var(--destructive); }

  .toggles, .moves { display: flex; flex: none; gap: 2px; }
  .fold { display: none; flex: none; }
  .close { flex: none; margin-inline-start: auto; }

  .tool {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--muted-foreground);
    cursor: default;
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      color var(--duration-fast) ease,
      transform var(--duration-fast) var(--ease-out);
  }
  .tool.case { font-size: var(--text-secondary); font-weight: 600; }
  .chevron { display: grid; }
  @media (hover: hover) and (pointer: fine) {
    .tool:not(:disabled):hover { background: var(--accent); color: var(--foreground); }
  }
  .tool:not(:disabled):active { transform: scale(0.97); }
  .tool:disabled { opacity: 0.45; }
  .tool[aria-pressed='true'],
  .tool.on {
    border-color: var(--selected-border);
    background: var(--selected);
    color: var(--foreground);
  }

  @container (max-width: 520px) {
    .fold { display: block; }
    .toggles:not(.expanded) { display: none; }
    .toggles.expanded { animation: none; }
    .field { min-width: 96px; }
  }

  @keyframes step-in {
    from { opacity: 0; transform: translateY(-6px); }
  }
  @keyframes edge-draw {
    from { transform: scaleX(0); }
  }
  @keyframes glass-tilt {
    50% { transform: rotate(-6deg); }
  }
  @keyframes field-flash {
    from { opacity: 0.4; }
    to { opacity: 0; }
  }
  @media (prefers-reduced-motion: reduce) {
    .bar::after, .glass { animation: none; }
    .tool:not(:disabled):active { transform: none; }
    .step { animation-name: step-fade; animation-delay: 0s; }
  }
  @keyframes step-fade {
    from { opacity: 0; }
  }

  @media (forced-colors: active) {
    .bar { background: Canvas; color: CanvasText; }
    .bar::after { background: CanvasText; }
    .field { border-color: FieldText; background: Field; color: FieldText; }
    .field:focus-within { outline-color: Highlight; }
    .glass, .placeholder, input { color: FieldText; }
    .count, .none, .message.failed { color: CanvasText; }
    .tool { color: ButtonText; }
    .tool:disabled { color: GrayText; opacity: 1; }
    .tool[aria-pressed='true'], .tool.on {
      border-color: Highlight;
      background: Highlight;
      color: HighlightText;
      forced-color-adjust: none;
    }
  }
</style>

<script lang="ts">
  // What's new in a version that is ready, and the one place that installs it.
  // It lies over the rail and the content area. Rust has hidden the service
  // page before this is drawn, because a native page would cover it.
  import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
  import DotIcon from '@lucide/svelte/icons/dot';
  import SparklesIcon from '@lucide/svelte/icons/sparkles';
  import TrendingUpIcon from '@lucide/svelte/icons/trending-up';
  import WrenchIcon from '@lucide/svelte/icons/wrench';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { fade, type TransitionConfig } from 'svelte/transition';
  import { APP_NAME } from '$lib/brand';
  import OrioleMark from '$lib/components/brand/OrioleMark.svelte';
  import ProgressRing from '$lib/components/brand/ProgressRing.svelte';
  import { Button } from '$lib/components/ui/button';
  import { lock } from '$lib/lock.svelte';
  import { easeOut, reducedMotion } from '$lib/motion';
  import { parseReleaseNotes, type NoteKind } from '$lib/releaseNotes';
  import { releasedLabel, sizeLabel } from '$lib/updateLabels';
  import { megabytes } from '$lib/updateProgress';
  import { updates, type AvailableUpdate, type PopupChoice } from '$lib/updates.svelte';
  import UpdateProgress from './UpdateProgress.svelte';

  let { update: offered, choose, gone }: {
    update: AvailableUpdate;
    choose: (choice: PopupChoice) => void;
    /** The popup has faded out, so the service page may come back. */
    gone: () => void;
  } = $props();

  // The same version for as long as the card is there, also while it fades out.
  const update = untrack(() => offered);

  const ICONS: Record<NoteKind, typeof DotIcon> = {
    added: SparklesIcon,
    improved: TrendingUpIcon,
    fixed: WrenchIcon,
    other: DotIcon,
  };
  /** The first lines of the notes arrive one after another. The rest are simply there. */
  const CASCADE = 8;
  /** When the entrance is over. The keyboard goes to Update now then. */
  const SETTLED = 320;

  let card: HTMLElement;
  let primary: HTMLElement | null = $state(null);
  let retry: HTMLElement | null = $state(null);
  let scroller: HTMLElement | undefined = $state();
  let notes: HTMLElement | undefined = $state();
  let fadeTop = $state(false);
  let fadeBottom = $state(false);
  let linkError = $state('');

  const parsed = parseReleaseNotes(update.notes);
  /** Each section with the place its heading has in the cascade. Its items follow it. */
  let place = 0;
  const sections = parsed.sections.map((section) => {
    const first = place;
    place += (section.title ? 1 : 0) + section.items.length;
    return { ...section, first };
  });
  const about = [releasedLabel(update.date, Date.now()), sizeLabel(update.sizeBytes)].filter(Boolean).join(' · ');

  let failed = $derived(updates.phase === 'error' && updates.failed === 'install');
  let view = $derived(updates.underway ? 'progress' : failed ? 'failed' : 'choice');

  const step = (index: number) => (index < CASCADE ? index : undefined);

  onMount(() => {
    // Until then, keys must not reach what lies under the popup.
    card.focus({ preventScroll: true });
    const timer = setTimeout(() => {
      // Someone who is already tabbing through the card keeps their place.
      if (document.activeElement === card) (primary ?? retry)?.focus({ preventScroll: true });
    }, SETTLED);
    return () => clearTimeout(timer);
  });

  // The buttons make way for the progress, and come back as Try again.
  $effect(() => {
    if (view === 'progress') card.focus({ preventScroll: true });
    else if (view === 'failed') retry?.focus({ preventScroll: true });
  });

  function measure() {
    if (!scroller) return;
    const { scrollTop, scrollHeight, clientHeight } = scroller;
    fadeTop = scrollTop > 1;
    fadeBottom = scrollTop + clientHeight < scrollHeight - 1;
  }

  $effect(() => {
    if (!scroller || !notes) return;
    const observer = new ResizeObserver(measure);
    observer.observe(scroller);
    observer.observe(notes);
    return () => observer.disconnect();
  });

  /** Tab stays inside the card. The title bar is for the mouse meanwhile. */
  function keydown(event: KeyboardEvent) {
    if (event.key !== 'Tab') return;
    const stops = [...card.querySelectorAll<HTMLElement>('button:not(:disabled), [tabindex="0"]')]
      .filter((node) => !node.closest('[inert]'));
    const first = stops[0];
    const last = stops.at(-1);
    const at = document.activeElement;
    if (!first || !last) {
      event.preventDefault();
    } else if (event.shiftKey && (at === first || at === card)) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && at === last) {
      event.preventDefault();
      first.focus();
    }
  }

  async function openRelease() {
    linkError = '';
    try {
      await invoke('open_link', { target: { kind: 'release', version: update.version } });
    } catch (cause) {
      linkError = String(cause);
    }
  }

  // Locking takes the popup away at once, so nothing is left over the lock screen.
  function clear(_: Element): TransitionConfig {
    return { duration: lock.phase === 'open' ? 160 : 0, easing: easeOut, css: (t) => `opacity: ${t};` };
  }

  function sink(_: Element): TransitionConfig {
    const still = reducedMotion();
    return {
      duration: lock.phase === 'open' ? 120 : 0,
      easing: easeOut,
      css: (t) => `opacity: ${t};${still ? '' : ` transform: scale(${0.98 + 0.02 * t});`}`,
    };
  }
</script>

<div class="layer">
  <!-- A click beside the card does nothing, and doesn't take the keyboard from it either. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="scrim" onmousedown={(event) => event.preventDefault()} out:clear onoutroend={gone}></div>

  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="card"
    role="dialog"
    aria-modal="true"
    aria-labelledby="update-title"
    aria-describedby="update-versions"
    tabindex="-1"
    bind:this={card}
    onkeydown={keydown}
    out:sink
  >
    <header>
      <div class="emblem" aria-hidden="true">
        <span class="hop"><OrioleMark size={48} /></span>
        <span class="sparkle"><SparklesIcon size={14} strokeWidth={2} /></span>
      </div>
      <p class="eyebrow">Update available</p>
      <h2 id="update-title">{APP_NAME} {update.version} is ready</h2>
      <p class="versions" id="update-versions">
        <span class="sr-only">From version {update.current} to {update.version}.</span>
        <span aria-hidden="true">{update.current}</span>
        <ArrowRightIcon size={14} strokeWidth={2} aria-hidden="true" />
        <span class="pill" aria-hidden="true">{update.version}</span>
        {#if about}<span class="facts">{about}</span>{/if}
      </p>
    </header>

    <!-- It scrolls, so the arrow keys must be able to reach it. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div
      class="scroller"
      role="region"
      aria-label="What's new"
      tabindex={fadeTop || fadeBottom ? 0 : undefined}
      data-fade-top={fadeTop || undefined}
      data-fade-bottom={fadeBottom || undefined}
      bind:this={scroller}
      onscroll={measure}
    >
      <div class="notes" bind:this={notes}>
        {#if parsed.summary}<p class="summary">{parsed.summary}</p>{/if}
        {#each sections as section, index (index)}
          {@const Icon = ICONS[section.kind]}
          {@const items = section.first + (section.title ? 1 : 0)}
          <section>
            {#if section.title}
              <h3 data-step={step(section.first)}>
                <span class="badge" aria-hidden="true"><Icon size={12} strokeWidth={2} /></span>
                {section.title}
              </h3>
            {/if}
            <ul>
              {#each section.items as item, at (at)}
                <li data-step={step(items + at)}>{item}</li>
              {/each}
            </ul>
          </section>
        {/each}
        {#if !parsed.summary && !sections.length}
          <p class="summary">This update includes improvements and fixes.</p>
        {/if}
        <div class="more">
          <Button variant="ghost" size="sm" onclick={openRelease}>See full release notes</Button>
          {#if linkError}<p class="error" role="alert">{linkError}</p>{/if}
        </div>
      </div>
    </div>

    <footer>
      <div class="actions">
        {#if view === 'choice'}
          <div class="choice" transition:fade={{ duration: 160, easing: easeOut }}>
            <Button class="grow" bind:ref={primary} onclick={() => updates.install()}>Update now</Button>
            <Button variant="ghost" onclick={() => choose('later')}>Later</Button>
            <span class="skip">
              <Button variant="ghost" size="xs" onclick={() => choose('skip')}>Skip this version</Button>
            </span>
          </div>
        {:else if view === 'failed'}
          <div class="failed" transition:fade={{ duration: 160, easing: easeOut }}>
            <p class="error" role="alert">{updates.error}</p>
            <div class="again">
              <Button size="sm" bind:ref={retry} onclick={() => updates.retry()}>Try again</Button>
              <Button variant="ghost" size="sm" onclick={() => choose('later')}>Later</Button>
            </div>
          </div>
        {:else}
          <div class="progress" transition:fade={{ duration: 160, easing: easeOut }}>
            {#if updates.phase === 'installing'}
              <p class="line"><ProgressRing size={16} /> Installing… {APP_NAME} will reopen in a moment.</p>
            {:else}
              <UpdateProgress />
              <p class="line">
                Downloading…
                <span class="size" aria-hidden="true">{megabytes(updates.progress.downloaded, updates.progress.total)}</span>
              </p>
            {/if}
          </div>
        {/if}
      </div>
      <p class="sr-only" aria-live="polite">
        {#if updates.phase === 'downloading'}Downloading the update.
        {:else if updates.phase === 'installing'}Installing. {APP_NAME} will reopen in a moment.{/if}
      </p>
      <p class="hint">{APP_NAME} will close, install the update and reopen. Your sign-ins stay.</p>
    </footer>
  </div>
</div>

<style>
  .layer {
    position: absolute;
    inset: 0;
    z-index: 1;
    display: grid;
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    place-items: center;
  }
  .scrim {
    position: absolute;
    inset: 0;
    background: color-mix(in srgb, var(--background) 72%, transparent);
    animation: appear var(--duration-theme) var(--ease-out);
  }

  .card {
    --pad: 28px;
    position: relative;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    width: min(460px, calc(100% - 32px));
    max-height: calc(100% - 48px);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
    color: var(--card-foreground);
    animation: card-in 280ms var(--ease-out) 40ms backwards;
  }
  .card:focus { outline: none; }
  /* A quiet lit edge along the top. */
  .card::before {
    content: '';
    position: absolute;
    top: 0;
    inset-inline: 24px;
    height: 1px;
    background: color-mix(in srgb, var(--primary) 18%, transparent);
    animation: edge-draw 320ms var(--ease-in-out) 40ms backwards;
  }

  header {
    display: grid;
    flex: none;
    justify-items: center;
    padding: var(--pad) var(--pad) 16px;
    text-align: center;
  }
  .emblem {
    position: relative;
    display: grid;
    place-items: center;
    width: 72px;
    height: 72px;
    margin-bottom: 12px;
    border-radius: 50%;
    background: color-mix(in srgb, var(--primary) 10%, transparent);
    color: var(--primary);
  }
  .hop { display: grid; }
  .sparkle { position: absolute; top: 2px; right: 2px; display: grid; }
  p, h2, h3 { margin: 0; }
  .eyebrow { color: var(--primary); font-size: var(--text-caption); letter-spacing: 0.04em; }
  h2 {
    margin-top: 2px;
    font-family: var(--font-display);
    font-size: var(--text-display);
    font-weight: 600;
    letter-spacing: -0.02em;
    line-height: 1.2;
    overflow-wrap: anywhere;
    text-wrap: balance;
  }
  .versions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: 4px 8px;
    margin-top: 8px;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }
  .pill {
    padding: 1px 8px;
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--primary) 12%, transparent);
    color: var(--primary);
    font-weight: 500;
  }

  .scroller {
    flex: 0 1 auto;
    min-height: 0;
    overflow: hidden auto;
    padding-inline: var(--pad);
    scrollbar-width: thin;
    scrollbar-color: var(--input) transparent;
  }
  .scroller:focus-visible { outline-offset: -2px; }
  .scroller[data-fade-top] { mask-image: linear-gradient(to bottom, transparent, black 16px); }
  .scroller[data-fade-bottom] { mask-image: linear-gradient(to top, transparent, black 16px); }
  .scroller[data-fade-top][data-fade-bottom] {
    mask-image: linear-gradient(to bottom, transparent, black 16px, black calc(100% - 16px), transparent);
  }
  .notes { display: grid; gap: 16px; padding-block: 4px 12px; }
  .summary { color: var(--muted-foreground); font-size: var(--text-body); text-align: center; text-wrap: pretty; overflow-wrap: anywhere; }
  h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
    font-size: var(--text-secondary);
    font-weight: 500;
    line-height: 20px;
  }
  .badge {
    display: grid;
    flex: none;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--primary) 12%, transparent);
    color: var(--primary);
  }
  ul { display: grid; gap: 6px; margin: 0; padding: 0; list-style: none; }
  li {
    position: relative;
    padding-inline-start: 28px;
    font-size: var(--text-body);
    line-height: 1.5;
    overflow-wrap: anywhere;
  }
  li::before {
    content: '';
    position: absolute;
    top: calc(0.75em - 2px);
    left: 8px;
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--primary);
  }
  .more { display: grid; justify-items: center; color: var(--muted-foreground); }

  footer {
    flex: none;
    padding: 16px var(--pad) 20px;
    border-top: 1px solid var(--border);
  }
  /* The buttons and the progress take turns in one cell of a fixed height. */
  .actions { display: grid; align-items: center; min-height: 68px; }
  .actions > * { grid-area: 1 / 1; min-width: 0; }
  .choice { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .choice :global(.grow) { flex: 1; }
  .skip { display: grid; flex: 1 0 100%; justify-items: center; color: var(--muted-foreground); }
  .progress { display: grid; gap: 10px; }
  .line {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    font-size: var(--text-secondary);
  }
  .size { color: var(--muted-foreground); font-variant-numeric: tabular-nums; }
  .failed { display: grid; justify-items: center; gap: 8px; text-align: center; }
  .again { display: flex; gap: 8px; }
  .error { color: var(--destructive); font-size: var(--text-secondary); text-wrap: pretty; }
  .hint {
    margin-top: 10px;
    color: var(--muted-foreground);
    font-size: var(--text-caption);
    text-align: center;
    text-wrap: pretty;
  }

  @media (max-width: 559px) {
    .card { --pad: 20px; }
  }
  /* A low window: the header lies on its side and Skip joins the row, so the notes keep their room. */
  @media (max-height: 599px) {
    .card { --pad: 20px; max-height: calc(100% - 24px); }
    header {
      grid-template-columns: auto minmax(0, 1fr);
      column-gap: 14px;
      justify-items: start;
      padding-bottom: 12px;
      text-align: start;
    }
    .emblem { grid-row: 1 / 4; align-self: center; margin-bottom: 0; }
    h2 { font-size: var(--text-wordmark); }
    .versions { justify-content: flex-start; margin-top: 4px; }
    .actions { min-height: 60px; }
    .skip { flex: none; }
    footer { padding-block: 10px 12px; }
    .hint { margin-top: 4px; }
  }

  .eyebrow, h2, .versions { animation: rise var(--duration) var(--ease-out) 120ms backwards; }
  h2 { animation-delay: 160ms; }
  .versions { animation-delay: 200ms; }
  .pill { animation: appear 200ms var(--ease-out) 400ms backwards; }
  [data-step] { animation: rise var(--duration) var(--ease-out) 240ms backwards; }
  [data-step='1'] { animation-delay: 268ms; }
  [data-step='2'] { animation-delay: 296ms; }
  [data-step='3'] { animation-delay: 324ms; }
  [data-step='4'] { animation-delay: 352ms; }
  [data-step='5'] { animation-delay: 380ms; }
  [data-step='6'] { animation-delay: 408ms; }
  [data-step='7'] { animation-delay: 436ms; }
  .sparkle { animation: twinkle 320ms var(--ease-out) 240ms backwards; }
  .hop { animation: service-hop var(--duration-hop) var(--ease-out) 240ms; }

  @keyframes appear {
    from { opacity: 0; }
  }
  @keyframes card-in {
    from { opacity: 0; transform: translateY(12px) scale(0.97); }
  }
  @keyframes edge-draw {
    from { transform: scaleX(0.4); }
  }
  @keyframes rise {
    from { opacity: 0; transform: translateY(6px); }
  }
  @keyframes twinkle {
    from { opacity: 0; }
    50% { opacity: 1; transform: rotate(12deg); }
    to { transform: none; }
  }
  @media (prefers-reduced-motion: reduce) {
    .card, .eyebrow, h2, .versions, [data-step], .sparkle { animation-name: appear; animation-delay: 0s; }
    .card::before, .hop { animation: none; }
  }

  @media (forced-colors: active) {
    .scrim { background: Canvas; }
    .card { border-color: CanvasText; background: Canvas; color: CanvasText; }
    .card::before { background: transparent; }
    .emblem, .badge, .eyebrow, .versions, .summary, .more, .hint, .error, .skip, .size { color: CanvasText; }
    footer { border-top-color: CanvasText; }
    .pill, li::before { background: Highlight; color: HighlightText; forced-color-adjust: none; }
  }
</style>

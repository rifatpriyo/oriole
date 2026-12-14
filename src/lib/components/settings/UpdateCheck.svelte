<script lang="ts">
  // Updates, in About: what is waiting, checking by hand, and the weekly check.
  // Installing happens in the popup only. What it is doing shows here too.
  import { invoke } from '@tauri-apps/api/core';
  import { tick } from 'svelte';
  import { APP_NAME } from '$lib/brand';
  import ProgressRing from '$lib/components/brand/ProgressRing.svelte';
  import { Button } from '$lib/components/ui/button';
  import { Label } from '$lib/components/ui/label';
  import { Switch } from '$lib/components/ui/switch';
  import UpdateProgress from '$lib/components/updates/UpdateProgress.svelte';
  import { SaveQueue } from '$lib/saveQueue';
  import { megabytes } from '$lib/updateProgress';
  import { updates } from '$lib/updates.svelte';

  let root: HTMLDivElement | undefined = $state();
  let autoError = $state('');
  let openError = $state('');

  let phase = $derived(updates.phase);

  // The tray's Check for updates opens Settings at its top. Bring About into
  // view, and again once the answer has made it taller.
  $effect(() => {
    const checking = phase === 'checking';
    if (!updates.revealing || !root) return;
    (root.closest('section') ?? root).scrollIntoView({ block: 'start' });
    if (!checking) updates.revealing = false;
  });

  // The pressed button is disabled or replaced while this runs. If that lost
  // the keyboard focus, hand it to the next action.
  async function run(action: () => Promise<unknown>) {
    openError = '';
    try {
      await action();
    } catch (cause) {
      openError = String(cause);
    }
    await tick();
    const focused = document.activeElement;
    // The popup has the keyboard once it is open.
    if (updates.popup) return;
    if (!focused || focused === document.body || focused.matches(':disabled')) {
      root?.querySelector<HTMLButtonElement>('.line button:not(:disabled)')?.focus({ preventScroll: true });
    }
  }

  const autoQueue = new SaveQueue<'auto', boolean>({
    save: (_, on) => invoke('set_auto_update_check', { on }),
    rollback: (_, saved) => {
      updates.auto = saved;
      autoError = 'Could not save the update setting.';
    },
  });

  function setAuto(on: boolean) {
    const shown = updates.auto;
    updates.auto = on;
    autoError = '';
    void autoQueue.set('auto', on, shown);
  }
</script>

<div class="update" bind:this={root}>
  {#if updates.available && !updates.underway}
    <div class="line">
      {#if updates.offered}
        <Button size="sm" aria-haspopup="dialog" onclick={() => run(() => invoke('open_update_popup'))}>See what's new</Button>
        <p class="status">Version {updates.offered.version} is available.</p>
      {:else}
        <p class="status">You skipped version {updates.available.version}.</p>
        <Button variant="ghost" size="sm" onclick={() => run(() => invoke('unskip_update'))}>Show it again</Button>
      {/if}
    </div>
    {#if openError}<p class="error" role="alert">{openError}</p>{/if}
  {/if}

  <div class="line">
    {#if !updates.underway}
      {#if phase === 'error'}
        <Button variant="secondary" size="sm" onclick={() => run(() => updates.retry())}>Try again</Button>
      {:else}
        <Button variant="secondary" size="sm" disabled={phase === 'checking'} onclick={() => run(() => updates.check())}>
          {#if phase === 'checking'}
            <ProgressRing size={14} /> Checking…
          {:else}
            Check for updates
          {/if}
        </Button>
      {/if}
    {/if}
    <!-- The sizes change many times a second, so screen readers get them from the progress bar instead. -->
    <p class="status" class:error={phase === 'error'} aria-live="polite">
      {#if phase === 'checking'}
        <span class="sr-only">Checking for updates…</span>
      {:else if phase === 'current' && !updates.available}
        You have the latest version.
      {:else if phase === 'downloading'}
        Downloading…
        <span class="size" aria-hidden="true">{megabytes(updates.progress.downloaded, updates.progress.total)}</span>
      {:else if phase === 'installing'}
        Installing… {APP_NAME} will reopen in a moment.
      {:else if phase === 'error'}
        {updates.error}
      {/if}
    </p>
    {#if phase === 'installing'}<ProgressRing size={14} />{/if}
  </div>
  {#if phase === 'downloading'}<UpdateProgress />{/if}

  <div class="auto">
    <div class="text">
      <Label for="auto-update-check">Check for updates automatically</Label>
      <p id="auto-update-check-help">
        {APP_NAME} checks GitHub once a week. Nothing downloads until you choose Update now.
      </p>
    </div>
    <Switch id="auto-update-check" aria-describedby="auto-update-check-help"
      bind:checked={() => updates.auto, (value) => setAuto(value)} />
  </div>
  {#if autoError}<p class="error" role="alert">{autoError}</p>{/if}
</div>

<style>
  .update { margin-bottom: 16px; }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
    min-height: 32px;
  }
  .line + .line { margin-top: 8px; }
  p {
    margin: 0;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    overflow-wrap: anywhere;
  }
  .status { min-width: 0; color: var(--foreground); }
  .error, .status.error { color: var(--destructive); }
  .size { font-variant-numeric: tabular-nums; }

  .auto {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-top: 12px;
  }
  .text { min-width: 0; }
  .text :global(label) { font-size: var(--text-body); font-weight: 500; }
  .text p { max-width: 65ch; margin-top: 2px; text-wrap: pretty; }
</style>

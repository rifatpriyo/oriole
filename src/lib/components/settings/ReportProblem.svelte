<script lang="ts">
  // Report a problem, in About. Rust writes the report and opens it in the
  // browser or the mail app (outside.rs). Nothing is sent from here.
  import BugIcon from '@lucide/svelte/icons/bug';
  import MailIcon from '@lucide/svelte/icons/mail';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy } from 'svelte';
  import { fade } from 'svelte/transition';
  import { APP_NAME } from '$lib/brand';
  import { Button } from '$lib/components/ui/button';
  import { easeOut } from '$lib/motion';

  let summary = $state('');
  let error = $state('');
  let copied = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  onDestroy(() => clearTimeout(timer));

  async function report(kind: 'issue' | 'email') {
    error = '';
    try {
      await invoke('open_link', { target: { kind, summary } });
      summary = '';
    } catch (cause) {
      error = String(cause);
    }
  }

  /** The older way to copy, for when the clipboard can't be written to directly. */
  function copyOldWay(text: string) {
    const focused = document.activeElement;
    const field = document.createElement('textarea');
    field.className = 'sr-only';
    field.value = text;
    document.body.append(field);
    field.select();
    const done = document.execCommand('copy');
    field.remove();
    if (focused instanceof HTMLElement) focused.focus({ preventScroll: true });
    if (!done) throw new Error('not copied');
  }

  async function copy() {
    error = '';
    clearTimeout(timer);
    try {
      const details = await invoke<string>('report_details');
      await navigator.clipboard.writeText(details).catch(() => copyOldWay(details));
      copied = true;
      timer = setTimeout(() => (copied = false), 1500);
    } catch {
      copied = false;
      error = 'Could not copy the details.';
    }
  }
</script>

<div class="report" role="group" aria-labelledby="report-heading">
  <h3 id="report-heading">Report a problem</h3>
  <p>Found a bug? Tell me what happened and I'll look into it.</p>
  <input
    type="text"
    maxlength="200"
    autocomplete="off"
    aria-labelledby="report-heading"
    placeholder="What went wrong? (optional)"
    bind:value={summary}
  />
  <div class="buttons">
    <Button variant="secondary" size="sm" onclick={() => report('issue')}>
      <BugIcon aria-hidden="true" /> Report on GitHub
    </Button>
    <Button variant="ghost" size="sm" onclick={() => report('email')}>
      <MailIcon aria-hidden="true" /> Send an email
    </Button>
  </div>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <p class="caption">
    GitHub needs an account. Email works without one. Both include your {APP_NAME}, Windows and WebView2 versions,
    your theme and sidebar position, and nothing else.
  </p>
  <div class="copy">
    <Button variant="ghost" size="xs" onclick={copy}>Copy details</Button>
    <span class="caption" aria-live="polite">
      {#if copied}<span transition:fade={{ duration: 160, easing: easeOut }}>Copied</span>{/if}
    </span>
  </div>
</div>

<style>
  .report {
    margin-top: 16px;
    padding-top: 16px;
    border-top: 1px solid var(--border);
  }
  h3 { margin: 0; font-size: var(--text-body); font-weight: 500; }
  p { max-width: 65ch; margin: 2px 0 0; color: var(--muted-foreground); font-size: var(--text-secondary); text-wrap: pretty; }
  input {
    box-sizing: border-box;
    width: 100%;
    height: 36px;
    margin-block: 10px;
    padding-inline: 10px;
    border: 1px solid var(--input);
    border-radius: 8px;
    background: var(--background);
    color: var(--foreground);
    font: inherit;
    font-size: var(--text-body);
  }
  input::placeholder { color: var(--muted-foreground); opacity: 1; }
  input:focus-visible { outline: 2px solid var(--ring); outline-offset: -1px; }
  .buttons { display: flex; flex-wrap: wrap; gap: 8px; }
  p.caption { margin-top: 8px; }
  .caption { color: var(--muted-foreground); font-size: var(--text-caption); }
  /* The address in it can be selected and copied. */
  .error { margin-top: 8px; color: var(--destructive); user-select: text; overflow-wrap: anywhere; }
  .copy { display: flex; align-items: center; gap: 8px; margin-top: 4px; color: var(--muted-foreground); }

  @media (forced-colors: active) {
    .report { border-top-color: CanvasText; }
    input { border-color: FieldText; background: Field; color: FieldText; }
  }
</style>

<script lang="ts">
  // Report a problem, in About. The title bar's coffee button opens the same report.
  import BugIcon from '@lucide/svelte/icons/bug';
  import MailIcon from '@lucide/svelte/icons/mail';
  import { fade } from 'svelte/transition';
  import { APP_NAME } from '$lib/brand';
  import { Button } from '$lib/components/ui/button';
  import { easeOut } from '$lib/motion';
  import { words } from '$lib/platform';
  import { LONGEST_SUMMARY, Report, type ReportKind } from '$lib/report.svelte';

  const report = new Report();

  async function send(kind: ReportKind) {
    if (await report.open(kind)) report.summary = '';
  }
</script>

<div class="report" role="group" aria-labelledby="report-heading">
  <h3 id="report-heading">Report a problem</h3>
  <p>Found a bug? Tell me what happened and I'll look into it.</p>
  <input
    type="text"
    maxlength={LONGEST_SUMMARY}
    autocomplete="off"
    aria-labelledby="report-heading"
    placeholder="What went wrong? (optional)"
    bind:value={report.summary}
  />
  <div class="buttons">
    <Button variant="secondary" size="sm" onclick={() => send('issue')}>
      <BugIcon aria-hidden="true" /> Report on GitHub
    </Button>
    <Button variant="ghost" size="sm" onclick={() => send('email')}>
      <MailIcon aria-hidden="true" /> Send an email
    </Button>
  </div>
  {#if report.error}<p class="error" role="alert">{report.error}</p>{/if}
  <p class="caption">
    GitHub needs an account. Email works without one. Both include your {APP_NAME}, {words.systemVersions},
    your theme and sidebar position, and nothing else.
  </p>
  <div class="copy">
    <Button variant="ghost" size="xs" onclick={() => report.copy()}>Copy details</Button>
    <span class="caption" aria-live="polite">
      {#if report.copied}<span transition:fade={{ duration: 160, easing: easeOut }}>Copied</span>{/if}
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

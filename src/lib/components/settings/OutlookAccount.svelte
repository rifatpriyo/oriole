<script lang="ts">
  // Which of Outlook's two web addresses opens. Microsoft's personal page
  // doesn't accept work and school accounts, and the other way round.
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { Button } from '$lib/components/ui/button';
  import { Label } from '$lib/components/ui/label';
  import { RadioGroup, RadioGroupItem } from '$lib/components/ui/radio-group';
  import { SaveQueue } from '$lib/saveQueue';
  import type { OutlookAccount } from '$lib/shell';

  const CHOICES: { value: OutlookAccount; label: string }[] = [
    { value: 'personal', label: 'Personal (Outlook.com)' },
    { value: 'work', label: 'Work or school' },
  ];

  let account = $state<OutlookAccount>();
  let loadFailed = $state(false);
  let error = $state('');

  onMount(load);

  function load() {
    loadFailed = false;
    void invoke<OutlookAccount>('outlook_account').then((saved) => (account = saved)).catch(() => (loadFailed = true));
  }

  const queue = new SaveQueue<'account', OutlookAccount>({
    save: (_, value) => invoke('set_outlook_account', { account: value }),
    rollback: (_, saved) => {
      account = saved;
      error = 'Could not save the Outlook account type.';
    },
  });

  function choose(value: string) {
    const next = CHOICES.find((choice) => choice.value === value)?.value;
    if (!next || !account || next === account) return;
    const shown = account;
    account = next;
    error = '';
    void queue.set('account', next, shown);
  }
</script>

<div class="outlook">
  <p class="title" id="outlook-account-label">Outlook account</p>
  <p id="outlook-account-help">Outlook opens on the page for this kind of account. Changing it closes Outlook if it is open.</p>
  <RadioGroup class="choices" aria-labelledby="outlook-account-label" aria-describedby="outlook-account-help"
    disabled={!account} bind:value={() => account ?? '', choose}>
    {#each CHOICES as { value, label } (value)}
      <span class="choice">
        <RadioGroupItem {value} id={`outlook-${value}`} />
        <Label for={`outlook-${value}`}>{label}</Label>
      </span>
    {/each}
  </RadioGroup>
</div>
{#if loadFailed}
  <div class="message-row">
    <p class="error" role="alert">Could not load the Outlook account type.</p>
    <Button variant="ghost" size="sm" onclick={load}>Try again</Button>
  </div>
{/if}
{#if error}<p class="error" role="alert">{error}</p>{/if}

<style>
  .outlook {
    margin-top: 12px;
    padding: 12px 16px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
  }
  p { max-width: 65ch; margin: 2px 0 0; color: var(--muted-foreground); font-size: var(--text-secondary); text-wrap: pretty; }
  .title { margin: 0; color: var(--foreground); font-size: var(--text-body); font-weight: 500; }
  .outlook :global(.choices) {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    width: auto;
    margin-top: 10px;
  }
  .choice { display: flex; align-items: center; gap: 8px; min-height: 24px; }
  .choice :global(label) { font-weight: 400; }
  .message-row { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; margin-top: 4px; }
  .error { color: var(--destructive); }

  @media (forced-colors: active) {
    .outlook { border-color: CanvasText; }
  }
</style>

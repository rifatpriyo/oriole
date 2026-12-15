<script lang="ts">
  // Which of Outlook's two web addresses one account opens. Microsoft's personal
  // page doesn't accept work and school accounts, and the other way round.
  import { invoke } from '@tauri-apps/api/core';
  import { Label } from '$lib/components/ui/label';
  import { RadioGroup, RadioGroupItem } from '$lib/components/ui/radio-group';
  import type { OutlookAccount, ServiceId } from '$lib/shell';

  const CHOICES: { value: OutlookAccount; label: string }[] = [
    { value: 'personal', label: 'Personal (Outlook.com)' },
    { value: 'work', label: 'Work or school' },
  ];

  let { id, name, saved, describedby }: {
    id: ServiceId;
    name: string;
    saved: OutlookAccount;
    describedby: string;
  } = $props();

  // Shown as chosen until Rust answers. It can also change from the menu on the tile.
  let account = $derived(saved);
  let saving = $state(false);
  let error = $state('');

  async function choose(value: string) {
    const next = CHOICES.find((choice) => choice.value === value)?.value;
    if (!next || next === account || saving) return;
    const before = account;
    account = next;
    saving = true;
    error = '';
    try {
      await invoke('set_account_outlook', { account: id, kind: next });
    } catch {
      account = before;
      error = 'Could not save the Outlook account type.';
    } finally {
      saving = false;
    }
  }
</script>

<RadioGroup class="outlook-choices" aria-label={`Account type of ${name}`} aria-describedby={describedby}
  bind:value={() => account, choose}>
  {#each CHOICES as { value, label } (value)}
    <span class="choice">
      <RadioGroupItem {value} id={`${id}-${value}`} />
      <Label for={`${id}-${value}`}>{label}</Label>
    </span>
  {/each}
</RadioGroup>
{#if error}<p class="error" role="alert">{error}</p>{/if}

<style>
  :global(.outlook-choices) {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    width: auto;
  }
  .choice { display: flex; align-items: center; gap: 8px; min-height: 24px; }
  .choice :global(label) { font-weight: 400; }
  .error { margin: 0; color: var(--destructive); font-size: var(--text-secondary); }
</style>

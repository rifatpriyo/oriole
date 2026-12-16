<script lang="ts">
  // One account in Settings: its name, Outlook's account type, and removing it.
  import { invoke } from '@tauri-apps/api/core';
  import { tick, untrack } from 'svelte';
  import { landing } from '$lib/accounts.svelte';
  import AccountChip from '$lib/components/shell/AccountChip.svelte';
  import { Button } from '$lib/components/ui/button';
  import { words } from '$lib/platform';
  import { serviceIcon, type Service } from '$lib/shell';
  import OutlookAccount from './OutlookAccount.svelte';

  let { service, removed }: {
    service: Service;
    /** Its row is gone, so the keyboard needs somewhere to go. */
    removed: () => void;
  } = $props();

  let account = $derived(service.account);
  let saved = $derived(account.nickname ?? '');
  // What is in the field. It follows the saved name, except while someone types.
  let name = $derived(saved);
  let confirming = $state(false);
  let removing = $state(false);
  let landed = $state(false);
  let failed = $state<{ message: string; retry: () => void } | null>(null);

  let row: HTMLLIElement | undefined = $state();
  let field: HTMLInputElement | undefined = $state();
  let removeButton = $state<HTMLElement | null>(null);
  let cancelButton = $state<HTMLElement | null>(null);

  // A menu on the tile, or Add account, asked for this row.
  $effect(() => {
    const target = landing.target;
    if (target?.account !== service.id) return;
    untrack(() => {
      landing.target = null;
      void land(target.focus);
    });
  });

  async function land(focus: 'name' | 'remove') {
    confirming = focus === 'remove' && account.slot > 1;
    landed = false;
    // Settings takes the focus as it opens, so this waits for that.
    await tick();
    landed = true;
    row?.scrollIntoView({ block: 'center' });
    if (confirming) cancelButton?.focus({ preventScroll: true });
    else {
      field?.focus({ preventScroll: true });
      field?.select();
    }
  }

  async function rename() {
    const next = name.trim();
    if (next === saved) {
      name = saved;
      return;
    }
    failed = null;
    try {
      await invoke('rename_account', { account: service.id, name: next || null });
    } catch (cause) {
      failed = { message: String(cause), retry: () => void rename() };
    }
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === 'Enter') void rename();
    // Esc first takes back what was typed. The next one closes Settings.
    if (event.key === 'Escape' && name !== saved) {
      event.preventDefault();
      name = saved;
    }
  }

  async function ask() {
    confirming = true;
    failed = null;
    await tick();
    cancelButton?.focus({ preventScroll: true });
  }

  async function cancel() {
    confirming = false;
    failed = null;
    await tick();
    removeButton?.focus({ preventScroll: true });
  }

  async function remove() {
    if (removing) return;
    removing = true;
    failed = null;
    try {
      await invoke('remove_account', { account: service.id });
      removed();
    } catch (cause) {
      failed = { message: String(cause), retry: () => void remove() };
    } finally {
      removing = false;
    }
  }
</script>

<li bind:this={row} class:landed onanimationend={(event) => { if (event.target === row) landed = false; }}>
  <span class="icon">
    <img src={serviceIcon(service.id)} alt="" width="24" height="24" />
    {#if account.count > 1}<AccountChip position={account.position} />{/if}
  </span>
  {#if confirming}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div class="confirm" role="group" aria-labelledby={`remove-${service.id}`}
      onkeydown={(event) => {
        // Esc answers this question, so it doesn't also close Settings.
        if (event.key !== 'Escape' || removing) return;
        event.preventDefault();
        void cancel();
      }}>
      <p id={`remove-${service.id}`}>
        <strong>Remove {service.name}?</strong>
        {words.removeAccount}
      </p>
      <div class="actions">
        <Button variant="destructive" size="sm" disabled={removing} onclick={remove}>Remove and sign out</Button>
        <Button bind:ref={cancelButton} variant="ghost" size="sm" disabled={removing} onclick={cancel}>Cancel</Button>
      </div>
    </div>
  {:else}
    <input
      type="text"
      maxlength="24"
      autocomplete="off"
      spellcheck="false"
      aria-label={`Name of ${account.defaultName}`}
      placeholder={account.defaultName}
      bind:this={field}
      bind:value={name}
      onblur={rename}
      onkeydown={keydown}
    />
    {#if account.outlook}
      <div class="kind">
        <OutlookAccount id={service.id} name={service.name} saved={account.outlook} describedby="outlook-kind-help" />
      </div>
    {/if}
    {#if account.slot > 1}
      <span class="remove">
        <Button bind:ref={removeButton} variant="ghost" size="sm" aria-label={`Remove ${service.name}`} onclick={ask}>Remove</Button>
      </span>
    {/if}
  {/if}
  {#if failed}
    <div class="message-row">
      <p class="error" role="alert">{failed.message}</p>
      <Button variant="ghost" size="sm" onclick={failed.retry}>Try again</Button>
    </div>
  {/if}
</li>

<style>
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
    min-height: 52px;
    padding: 10px 16px;
  }
  li :global(+ li) { border-top: 1px solid var(--border); }
  .icon {
    --chip-surface: var(--card);
    position: relative;
    flex: none;
    width: 24px;
    height: 24px;
  }
  .icon img { display: block; width: 24px; height: 24px; }
  input {
    box-sizing: border-box;
    flex: 0 1 220px;
    min-width: 120px;
    height: 32px;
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
  .remove { margin-inline-start: auto; color: var(--muted-foreground); }

  .confirm {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    min-width: 0;
    animation: confirm-in var(--duration) var(--ease-out);
  }
  @keyframes confirm-in { from { opacity: 0; } }
  .confirm p { flex: 1 1 240px; margin: 0; color: var(--muted-foreground); font-size: var(--text-secondary); text-wrap: pretty; }
  .confirm strong { display: block; color: var(--foreground); font-size: var(--text-body); font-weight: 500; }
  .actions { display: flex; gap: 4px; margin-inline-start: auto; }

  .message-row { display: flex; flex-basis: 100%; flex-wrap: wrap; align-items: center; gap: 4px 8px; }
  .error { margin: 0; color: var(--destructive); font-size: var(--text-secondary); }

  /* The row someone was sent to, for a moment. */
  @media (prefers-reduced-motion: no-preference) {
    .landed { animation: landed 900ms var(--ease-out); }
  }
  @keyframes landed { from { background: var(--accent); } }

  @media (forced-colors: active) {
    .icon { --chip-surface: Canvas; }
    input { border-color: FieldText; background: Field; color: FieldText; }
  }
</style>

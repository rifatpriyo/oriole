<script lang="ts">
  // The accounts of the services that can have several. Rust keeps the list and
  // tells the shell through services-changed.
  import { invoke } from '@tauri-apps/api/core';
  import PlusIcon from '@lucide/svelte/icons/plus';
  import { tick } from 'svelte';
  import { landing } from '$lib/accounts.svelte';
  import { Button } from '$lib/components/ui/button';
  import { baseService, MAX_ACCOUNTS, type BaseServiceId, type Service, type ServiceId } from '$lib/shell';
  import AccountRow from './AccountRow.svelte';

  let { services }: { services: Service[] } = $props();

  // In rail order. The first account of each service is always there.
  let groups = $derived(
    services
      .filter((service) => service.supportsAccounts && service.account.slot === 1)
      .map((first) => ({
        id: baseService(first.id),
        name: baseName(first),
        accounts: services.filter((service) => baseService(service.id) === first.id),
      })),
  );
  let adding = $state<BaseServiceId | null>(null);
  let failed = $state<{ id: BaseServiceId; message: string } | null>(null);
  let addButtons = $state<Partial<Record<BaseServiceId, HTMLElement | null>>>({});

  /** The service's own name: the first account is called that unless it was renamed. */
  function baseName(first: Service) {
    return first.account.defaultName;
  }

  async function add(id: BaseServiceId) {
    if (adding) return;
    adding = id;
    failed = null;
    try {
      const account = await invoke<ServiceId>('add_account', { serviceId: id });
      landing.target = { account, focus: 'name' };
    } catch (cause) {
      failed = { id, message: String(cause) };
    } finally {
      adding = null;
    }
  }

  async function focusAdd(id: BaseServiceId) {
    await tick();
    addButtons[id]?.focus({ preventScroll: true });
  }
</script>

<section aria-labelledby="accounts-heading">
  <header>
    <h2 id="accounts-heading">Accounts</h2>
    <p>Sign in to more than one account of the same service. Each account has its own tile and its own sign-in.</p>
  </header>
  {#each groups as { id, name, accounts } (id)}
    {@const full = accounts.length >= MAX_ACCOUNTS}
    <div class="service" role="group" aria-labelledby={`accounts-${id}`}>
      <h3 id={`accounts-${id}`}>{name}</h3>
      {#if id === 'outlook'}
        <p id="outlook-kind-help">
          Outlook opens on the page for each kind of account. Changing it closes that account if it is open.
        </p>
      {/if}
      <ul>
        {#each accounts as service (service.id)}
          <AccountRow {service} removed={() => focusAdd(id)} />
        {/each}
      </ul>
      <div class="add">
        <Button
          bind:ref={() => addButtons[id] ?? null, (element) => (addButtons[id] = element)}
          variant="secondary"
          size="sm"
          disabled={full || adding !== null}
          aria-label={`Add ${name} account`}
          aria-describedby={full ? `accounts-full-${id}` : undefined}
          onclick={() => add(id)}
        >
          <PlusIcon aria-hidden="true" /> Add account
        </Button>
        {#if full}<p id={`accounts-full-${id}`}>You can have up to {MAX_ACCOUNTS} {name} accounts.</p>{/if}
      </div>
      {#if failed?.id === id}
        <div class="message-row">
          <p class="error" role="alert">{failed.message}</p>
          <Button variant="ghost" size="sm" onclick={() => add(id)}>Try again</Button>
        </div>
      {/if}
    </div>
  {/each}
  <p class="caption">
    Each account uses its own memory, like a separate browser. Sleep to save memory, below, helps when you have many.
  </p>
</section>

<style>
  section { margin-top: 32px; }
  header { margin-bottom: 10px; }
  h2 {
    margin: 0;
    font-size: var(--text-heading);
    font-weight: 600;
    line-height: 1.2;
    text-wrap: balance;
  }
  h3 { margin: 0; font-size: var(--text-body); font-weight: 600; line-height: 1.2; }
  p {
    max-width: 65ch;
    margin: 2px 0 0;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    text-wrap: pretty;
  }
  .service + .service { margin-top: 20px; }
  ul {
    margin: 8px 0 0;
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
    list-style: none;
  }
  .add { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 12px; margin-top: 8px; }
  .add p { margin: 0; }
  .caption { margin-top: 14px; font-size: var(--text-caption); }
  .message-row { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; margin-top: 4px; }
  .error { margin: 0; color: var(--destructive); }

  @media (forced-colors: active) {
    ul { border-color: CanvasText; }
  }
</style>

<script lang="ts">
  // Services people add themselves. The list opens inside the pane, never as a
  // popover. Rust saves the choice and tells the shell through services-changed.
  import { invoke } from '@tauri-apps/api/core';
  import PlusIcon from '@lucide/svelte/icons/plus';
  import { tick } from 'svelte';
  import { Button } from '$lib/components/ui/button';
  import { Label } from '$lib/components/ui/label';
  import { RadioGroup, RadioGroupItem } from '$lib/components/ui/radio-group';
  import { serviceIcon, type Addon, type OutlookAccount } from '$lib/shell';

  let { addons }: { addons: Addon[] } = $props();

  let expanded = $state(false);
  let account = $state<OutlookAccount>('personal');
  let adding = $state<Addon | null>(null);
  let failed = $state<{ addon: Addon; message: string } | null>(null);
  let button = $state<HTMLElement | null>(null);

  let available = $derived(addons.filter((addon) => !addon.added));

  /** Gives the keyboard somewhere to go after a service's row disappears. */
  export function focus() {
    button?.focus({ preventScroll: true });
  }

  async function add(addon: Addon) {
    if (adding) return;
    adding = addon;
    failed = null;
    try {
      await invoke('add_service', {
        serviceId: addon.id,
        outlookAccount: addon.id === 'outlook' ? account : null,
      });
      expanded = false;
      await tick();
      focus();
    } catch (cause) {
      failed = { addon, message: String(cause) };
    } finally {
      adding = null;
    }
  }
</script>

<div class="more">
  <h3>More services</h3>
  <p>Add services that aren't in your sidebar yet.</p>
  <Button
    bind:ref={button}
    variant="secondary"
    size="sm"
    disabled={!available.length}
    aria-expanded={expanded && available.length > 0}
    aria-controls="more-services"
    onclick={() => (expanded = !expanded)}
  >
    {#if available.length}
      <PlusIcon aria-hidden="true" /> Add a service
    {:else}
      All services are added
    {/if}
  </Button>

  {#if expanded && available.length}
    <ul id="more-services">
      {#each available as addon (addon.id)}
        <li>
          <span class="name">
            <img src={serviceIcon(addon.id)} alt="" width="20" height="20" />
            {addon.name}
          </span>
          {#if addon.id === 'outlook'}
            <RadioGroup class="account" aria-label="Outlook account type"
              bind:value={() => account, (value) => { account = value === 'work' ? 'work' : 'personal'; }}>
              <span class="choice">
                <RadioGroupItem value="personal" id="outlook-personal" />
                <Label for="outlook-personal">Personal (Outlook.com)</Label>
              </span>
              <span class="choice">
                <RadioGroupItem value="work" id="outlook-work" />
                <Label for="outlook-work">Work or school</Label>
              </span>
            </RadioGroup>
          {/if}
          <span class="add">
            <Button size="sm" disabled={adding !== null} aria-label={`Add ${addon.name}`} onclick={() => add(addon)}>Add</Button>
          </span>
        </li>
      {/each}
    </ul>
  {/if}
</div>
{#if failed}
  {@const { addon, message } = failed}
  <div class="message-row">
    <p class="error" role="alert">{message}</p>
    <Button variant="ghost" size="sm" onclick={() => add(addon)}>Try again</Button>
  </div>
{/if}

<style>
  .more { margin-top: 20px; }
  h3 {
    margin: 0;
    font-size: var(--text-body);
    font-weight: 600;
    line-height: 1.2;
  }
  p {
    margin: 2px 0 10px;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
  }
  ul {
    margin: 10px 0 0;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
    list-style: none;
    animation: list-in var(--duration) var(--ease-out);
  }
  @keyframes list-in { from { opacity: 0; } }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    min-height: 52px;
    padding: 10px 16px;
  }
  li + li { border-top: 1px solid var(--border); }
  .name {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 112px;
  }
  .name img { flex: none; width: 20px; height: 20px; }
  li :global(.account) {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    width: auto;
  }
  .choice {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 24px;
  }
  .choice :global(label) { font-weight: 400; }
  .add { margin-inline-start: auto; }
  .message-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    margin-top: 4px;
  }
  .error { margin: 0; color: var(--destructive); }

  @media (forced-colors: active) {
    ul { border-color: CanvasText; }
  }
</style>

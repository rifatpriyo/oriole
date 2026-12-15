<script lang="ts">
  // Asks before taking an add-on out of the sidebar, inside its own row.
  import { Button } from '$lib/components/ui/button';

  let { name, accounts, busy, remove, cancel }: {
    name: string;
    /** How many accounts go with it. */
    accounts: number;
    busy: boolean;
    remove: (signOut: boolean) => void;
    cancel: () => void;
  } = $props();

  let signOut = $state(false);
  let panel: HTMLDivElement | undefined = $state();

  $effect(() => {
    panel?.focus({ preventScroll: true });
  });

  // Esc answers this question, so it doesn't also close Settings.
  function keydown(event: KeyboardEvent) {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    cancel();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="confirm" role="group" aria-label={`Remove ${name}`} tabindex="-1" bind:this={panel} onkeydown={keydown}>
  <p>Remove {name}{accounts > 1 ? ` and its ${accounts} accounts` : ''} from your sidebar?</p>
  <label>
    <input type="checkbox" bind:checked={signOut} disabled={busy} />
    Also sign out{accounts > 1 ? ' of every account' : ''} and delete its data
  </label>
  <div class="actions">
    <Button variant="destructive" size="sm" disabled={busy} onclick={() => remove(signOut)}>Remove</Button>
    <Button variant="ghost" size="sm" disabled={busy} onclick={cancel}>Cancel</Button>
  </div>
</div>

<style>
  .confirm {
    display: flex;
    grid-column: 1 / -1;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    padding-block: 4px;
    animation: confirm-in var(--duration) var(--ease-out);
  }
  .confirm:focus { outline: none; }
  @keyframes confirm-in { from { opacity: 0; } }
  p { margin: 0; font-weight: 500; }
  label {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
  }
  input {
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--primary);
  }
  .actions {
    display: flex;
    gap: 4px;
    margin-inline-start: auto;
  }
</style>

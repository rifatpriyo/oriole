<script lang="ts">
  // Which unused services sleep, and after how long. Rust does the waiting.
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { Button } from '$lib/components/ui/button';
  import { Label } from '$lib/components/ui/label';
  import { RadioGroup, RadioGroupItem } from '$lib/components/ui/radio-group';
  import { Switch } from '$lib/components/ui/switch';
  import { SaveQueue } from '$lib/saveQueue';
  import { serviceIcon, type Service, type ServiceId } from '$lib/shell';

  type SleepAfter = 5 | 15 | 30 | 60;
  type Sleep = { afterMinutes: SleepAfter; services: ServiceId[] };
  const TIMES: { minutes: SleepAfter; label: string }[] = [
    { minutes: 5, label: 'After 5 minutes' },
    { minutes: 15, label: 'After 15 minutes' },
    { minutes: 30, label: 'After 30 minutes' },
    { minutes: 60, label: 'After 1 hour' },
  ];

  let { services }: { services: Service[] } = $props();
  let sleep = $state<Sleep>();
  let loadFailed = $state(false);
  let error = $state('');

  onMount(load);

  function load() {
    loadFailed = false;
    void invoke<Sleep>('sleep_settings').then((settings) => {
      sleep = settings;
    }).catch(() => {
      loadFailed = true;
    });
  }

  function show(id: ServiceId, enabled: boolean) {
    if (!sleep) return;
    const others = sleep.services.filter((other) => other !== id);
    sleep.services = enabled ? [...others, id] : others;
  }

  // One file, so one queue: see saveQueue.ts.
  const queue = new SaveQueue<'after' | ServiceId, SleepAfter | boolean>({
    save: (key, value) =>
      key === 'after'
        ? invoke('set_sleep_after', { minutes: value })
        : invoke('set_service_sleep', { serviceId: key, enabled: value }),
    rollback: (key, saved) => {
      if (!sleep) return;
      if (key === 'after') sleep.afterMinutes = saved as SleepAfter;
      else show(key, saved === true);
      error = 'Could not save the sleep setting.';
    },
  });

  // An account that was removed took its choice along, and a new one may get its id.
  let ids = $derived(services.map(({ id }) => id).join());
  let loadedFor = untrack(() => ids);
  $effect(() => {
    if (ids === loadedFor) return;
    loadedFor = ids;
    void queue.idle().then(() => {
      queue.forget();
      load();
    });
  });

  function setAfter(value: string) {
    const option = TIMES.find(({ minutes }) => String(minutes) === value);
    if (!option || !sleep) return;
    const shown = sleep.afterMinutes;
    sleep.afterMinutes = option.minutes;
    error = '';
    void queue.set('after', option.minutes, shown);
  }

  function setService(id: ServiceId, enabled: boolean) {
    if (!sleep) return;
    const shown = sleep.services.includes(id);
    show(id, enabled);
    error = '';
    void queue.set(id, enabled, shown);
  }
</script>

<section aria-labelledby="sleep-heading">
  <header>
    <h2 id="sleep-heading">Sleep to save memory</h2>
    <p id="sleep-help">
      A sleeping service uses very little memory. It keeps your place and wakes when you open it, but you get no new
      badges or alerts from it until then.
    </p>
  </header>
  <div class="group">
    {#each services as { id, name } (id)}
      <div class="row">
        <Label for={`sleep-${id}`}>
          <img src={serviceIcon(id)} alt="" width="20" height="20" />
          {name}
        </Label>
        <Switch id={`sleep-${id}`} aria-describedby="sleep-help"
          bind:checked={() => sleep?.services.includes(id) ?? false, (value) => setService(id, value)}
          disabled={!sleep} />
      </div>
    {/each}
    <div class="after">
      <span class="label" id="sleep-after-label">Sleep when not used</span>
      <p id="sleep-after-help">
        The service you have open stays awake. So does one that is playing sound, using
        the microphone, saving a file or showing a pop-up window.
      </p>
      <RadioGroup class="choices" aria-labelledby="sleep-after-label" aria-describedby="sleep-after-help"
        disabled={!sleep?.services.length}
        bind:value={() => (sleep ? String(sleep.afterMinutes) : ''), (value) => setAfter(value)}>
        {#each TIMES as { minutes, label } (minutes)}
          <span class="choice">
            <RadioGroupItem value={String(minutes)} id={`sleep-after-${minutes}`} />
            <Label for={`sleep-after-${minutes}`}>{label}</Label>
          </span>
        {/each}
      </RadioGroup>
    </div>
  </div>
  {#if loadFailed}
    <div class="message-row">
      <p class="error" role="alert">Could not load the sleep settings.</p>
      <Button variant="ghost" size="sm" onclick={load}>Try again</Button>
    </div>
  {/if}
  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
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
  p {
    max-width: 65ch;
    margin: 2px 0 0;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    text-wrap: pretty;
  }
  .group {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 44px;
    padding: 8px 16px;
  }
  .row + .row, .after { border-top: 1px solid var(--border); }
  .row :global(label) {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 10px;
    font-size: var(--text-body);
    font-weight: 500;
  }
  .row img { flex: none; width: 20px; height: 20px; }
  .after { padding: 12px 16px; }
  .label { font-size: var(--text-body); font-weight: 500; }
  .after :global(.choices) {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
    gap: 6px 16px;
    margin-top: 10px;
  }
  .choice {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 24px;
  }
  .choice :global(label) { font-weight: 400; }
  .message-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    margin-top: 4px;
  }
  .error { margin-top: 8px; color: var(--destructive); }
  .message-row .error { margin-top: 0; }

  @media (forced-colors: active) {
    .group { border-color: CanvasText; }
  }
</style>

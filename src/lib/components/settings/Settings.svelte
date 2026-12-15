<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick, untrack } from 'svelte';
  import { landing } from '$lib/accounts.svelte';
  import { APP_NAME, TAGLINE } from '$lib/brand';
  import { Button } from '$lib/components/ui/button';
  import { Label } from '$lib/components/ui/label';
  import { RadioGroup, RadioGroupItem } from '$lib/components/ui/radio-group';
  import { Switch } from '$lib/components/ui/switch';
  import { dndUntil } from '$lib/dnd';
  import { dnd } from '$lib/dnd.svelte';
  import { SaveQueue } from '$lib/saveQueue';
  import { isMac, words } from '$lib/platform';
  import { LOCK_KEYS } from '$lib/shortcuts';
  import { lastCheckedLabel } from '$lib/updateLabels';
  import { updates } from '$lib/updates.svelte';
  import { serviceIcon, type Addon, type ConfigurableServiceId, type Service } from '$lib/shell';
  import DndControls from '$lib/components/dnd/DndControls.svelte';
  import OrioleMark from '$lib/components/brand/OrioleMark.svelte';
  import Keycaps from '$lib/components/shell/Keycaps.svelte';
  import Accounts from './Accounts.svelte';
  import ChangePin from './ChangePin.svelte';
  import MoreServices from './MoreServices.svelte';
  import RailPositionPicker from './RailPositionPicker.svelte';
  import RemoveService from './RemoveService.svelte';
  import ReportProblem from './ReportProblem.svelte';
  import SleepSettings from './SleepSettings.svelte';
  import SupportLine from './SupportLine.svelte';
  import ThemePicker from './ThemePicker.svelte';
  import UpdateCheck from './UpdateCheck.svelte';

  type AlertSettings = Partial<Record<ConfigurableServiceId, boolean>>;
  type TraySettings = { closeToTray: boolean; trayAvailable: boolean; preloadChats: ConfigurableServiceId[]; taskbarDot: boolean };
  type StartupRegistration = { enabled: boolean | null; error: string | null };

  let { open, services, addons }: { open: boolean; services: Service[]; addons: Addon[] } = $props();
  let heading: HTMLHeadingElement | undefined = $state();
  let alerts = $state<AlertSettings>({});
  let loadingAlerts = $state(true);
  let alertError = $state('');
  let previews = $state<boolean>();
  let previewError = $state('');
  let tray = $state<TraySettings>();
  let trayError = $state('');
  let preloadError = $state('');
  // Settings stays mounted, so each group loads once; a failed load offers Try again.
  let alertLoadFailed = $state(false);
  let previewLoadFailed = $state(false);
  let trayLoadFailed = $state(false);
  let startup = $state<StartupRegistration>();
  let version = $state('');

  let configurable = $derived(
    services.filter((service): service is Extract<Service, { supportsPreferences: true }> => service.supportsPreferences),
  );
  // The service itself, however many accounts it has and whatever they are called.
  let unconfigurable = $derived(
    services.filter(({ supportsPreferences, account }) => !supportsPreferences && account.slot === 1)
      .map(({ account }) => account.defaultName),
  );

  // Counted again each time Settings opens, because days may have passed.
  let lastChecked = $derived(open ? lastCheckedLabel(updates.lastChecked, Date.now()) : '');

  onMount(() => {
    loadAlerts();
    loadPreviews();
    loadTray();
    loadAutoLock();
    void getVersion().then((value) => (version = value)).catch(() => {});
  });

  function loadAlerts() {
    alertLoadFailed = false;
    void invoke<AlertSettings>('desktop_alerts').then((settings) => {
      alerts = settings;
      loadingAlerts = false;
      checkAlertsBlocked();
    }).catch(() => {
      alertLoadFailed = true;
    });
  }

  // macOS lets a person switch off all of an app's alerts, which no switch here
  // can undo. Looked at again when they come back from System Settings.
  let alertsBlocked = $state(false);

  function checkAlertsBlocked() {
    if (!isMac) return;
    void invoke<boolean>('desktop_alerts_blocked').then((blocked) => {
      alertsBlocked = blocked;
    }).catch(() => {});
  }

  $effect(() => {
    if (!isMac) return;
    const asked = listen('desktop-alerts-asked', checkAlertsBlocked);
    window.addEventListener('focus', checkAlertsBlocked);
    return () => {
      void asked.then((stop) => stop());
      window.removeEventListener('focus', checkAlertsBlocked);
    };
  });

  function loadPreviews() {
    previewLoadFailed = false;
    void invoke<boolean>('alert_previews').then((value) => {
      previews = value;
    }).catch(() => {
      previewLoadFailed = true;
    });
  }

  function loadTray() {
    trayLoadFailed = false;
    void invoke<TraySettings>('tray_settings').then((settings) => {
      tray = settings;
    }).catch(() => {
      trayLoadFailed = true;
    });
  }

  // Minutes away before oriole locks itself. Null: only when it starts.
  type AutoLock = 1 | 5 | 15 | 60 | null;
  const AUTO_LOCK: { minutes: AutoLock; label: string }[] = [
    { minutes: null, label: `Only when ${APP_NAME} starts` },
    { minutes: 1, label: 'After 1 minute away' },
    { minutes: 5, label: 'After 5 minutes away' },
    { minutes: 15, label: 'After 15 minutes away' },
    { minutes: 60, label: 'After 1 hour away' },
  ];
  let autoLock = $state<AutoLock>();
  let autoLockError = $state('');
  let autoLockLoadFailed = $state(false);
  let changingPin = $state(false);
  let pinChanged = $state(false);
  let lockError = $state(false);
  let changePinButton = $state<HTMLElement | null>(null);

  function loadAutoLock() {
    autoLockLoadFailed = false;
    void invoke<{ autoLock: AutoLock }>('lock_settings').then((settings) => {
      autoLock = settings.autoLock;
    }).catch(() => {
      autoLockLoadFailed = true;
    });
  }

  const lockQueue = new SaveQueue<'autoLock', AutoLock>({
    save: (_, minutes) => invoke('set_auto_lock', { minutes }),
    rollback: (_, saved) => {
      autoLock = saved;
      autoLockError = 'Could not save the lock setting.';
    },
  });

  function setAutoLock(value: string) {
    const option = AUTO_LOCK.find(({ minutes }) => String(minutes) === value);
    if (!option || autoLock === undefined) return;
    const shown = autoLock;
    autoLock = option.minutes;
    autoLockError = '';
    void lockQueue.set('autoLock', option.minutes, shown);
  }

  async function closeChangePin(changed: boolean) {
    changingPin = false;
    pinChanged = changed;
    await tick();
    changePinButton?.focus({ preventScroll: true });
  }

  function lockNow() {
    lockError = false;
    void invoke('lock_now').catch(() => (lockError = true));
  }

  let muteError = $state('');

  const muteQueue = new SaveQueue<'mute', boolean>({
    save: (_, enabled) => invoke('set_dnd_mute_services', { enabled }),
    rollback: (_, saved) => {
      dnd.current.muteServices = saved;
      muteError = 'Could not save the sound setting.';
    },
  });

  function setMuteServices(enabled: boolean) {
    const shown = dnd.current.muteServices;
    dnd.current.muteServices = enabled;
    muteError = '';
    void muteQueue.set('mute', enabled, shown);
  }

  function openStartupSettings() {
    void invoke('open_startup_settings').catch(console.error);
  }

  $effect(() => {
    if (!open) return;
    untrack(() => {
      if (!startupQueue.busy) startupChangeFailed = false;
      changingPin = false;
      pinChanged = false;
      void readStartupRegistration();
    });
  });

  $effect(() => {
    heading?.focus({ preventScroll: true });
  });

  // The palette asked for one section. It comes to the top, with the keyboard on its heading.
  $effect(() => {
    const { section } = landing;
    if (!open || !section) return;
    landing.section = null;
    void tick().then(() => {
      const title = document.getElementById(`${section}-heading`);
      if (!title) return;
      title.closest('section')?.scrollIntoView();
      title.tabIndex = -1;
      title.focus({ preventScroll: true });
    });
  });

  // Switches change on the click, and every click counts. Each settings file
  // has one queue that saves in order; a failed save rolls back only its own
  // switch. See saveQueue.ts.
  const alertQueue = new SaveQueue<ConfigurableServiceId, boolean>({
    save: (serviceId, enabled) => invoke('set_desktop_alert', { serviceId, enabled }),
    rollback: (serviceId, saved) => {
      alerts[serviceId] = saved;
      alertError = 'Could not save your desktop alert setting.';
    },
  });

  const previewQueue = new SaveQueue<'previews', boolean>({
    save: (_, enabled) => invoke('set_alert_previews', { enabled }),
    rollback: (_, saved) => {
      previews = saved;
      previewError = 'Could not save the message preview setting.';
    },
  });

  type WindowKey = 'closeToTray' | 'taskbarDot' | `preload:${ConfigurableServiceId}`;
  const windowQueue = new SaveQueue<WindowKey, boolean>({
    save: (key, enabled) => {
      if (key === 'closeToTray') return invoke('set_close_to_tray', { enabled });
      if (key === 'taskbarDot') return invoke('set_taskbar_dot', { enabled });
      return invoke('set_preload_chat', { serviceId: key.slice('preload:'.length), enabled });
    },
    rollback: (key, saved) => {
      if (!tray) return;
      if (key === 'closeToTray') {
        tray.closeToTray = saved;
        trayError = 'Could not save the window setting.';
      } else if (key === 'taskbarDot') {
        tray.taskbarDot = saved;
        trayError = 'Could not save the unread dot setting.';
      } else {
        showPreload(key.slice('preload:'.length) as ConfigurableServiceId, saved);
        preloadError = 'Could not save the load at sign-in setting.';
      }
    },
  });

  // An account that was removed took its choices along, and a new one may get its
  // id. So the switches are read again whenever the list of accounts changes.
  let ids = $derived(services.map(({ id }) => id).join());
  let loadedFor = untrack(() => ids);
  $effect(() => {
    if (ids === loadedFor) return;
    loadedFor = ids;
    void Promise.all([alertQueue.idle(), windowQueue.idle()]).then(() => {
      alertQueue.forget();
      windowQueue.forget();
      loadAlerts();
      loadTray();
    });
  });

  // Rust answers a failed change with the registration as it really is, so
  // the switch reads it again once the last save is done.
  let startupChangeFailed = $state(false);
  const startupQueue = new SaveQueue<'startup', boolean>({
    save: async (_, enabled) => {
      const result = await invoke<StartupRegistration>('set_startup_registration', { enabled });
      if (result.error || result.enabled !== enabled) throw new Error(result.error ?? 'not changed');
    },
    rollback: () => {
      startupChangeFailed = true;
    },
    settled: () => void readStartupRegistration(),
  });

  function setDesktopAlert(serviceId: ConfigurableServiceId, enabled: boolean) {
    if (loadingAlerts) return;
    const shown = !!alerts[serviceId];
    alerts[serviceId] = enabled;
    alertError = '';
    void alertQueue.set(serviceId, enabled, shown);
  }

  function setPreviews(enabled: boolean) {
    if (previews === undefined) return;
    const shown = previews;
    previews = enabled;
    previewError = '';
    void previewQueue.set('previews', enabled, shown);
  }

  function setCloseToTray(enabled: boolean) {
    if (!tray) return;
    const shown = tray.closeToTray;
    tray.closeToTray = enabled;
    trayError = '';
    void windowQueue.set('closeToTray', enabled, shown);
  }

  function setTaskbarDot(enabled: boolean) {
    if (!tray) return;
    const shown = tray.taskbarDot;
    tray.taskbarDot = enabled;
    trayError = '';
    void windowQueue.set('taskbarDot', enabled, shown);
  }

  function showPreload(serviceId: ConfigurableServiceId, enabled: boolean) {
    if (!tray) return;
    const others = tray.preloadChats.filter((id) => id !== serviceId);
    tray.preloadChats = enabled ? [...others, serviceId] : others;
  }

  function setPreloadChat(serviceId: ConfigurableServiceId, enabled: boolean) {
    if (!tray) return;
    const shown = tray.preloadChats.includes(serviceId);
    showPreload(serviceId, enabled);
    preloadError = '';
    void windowQueue.set(`preload:${serviceId}`, enabled, shown);
  }

  function setStartupRegistration(enabled: boolean) {
    if (!startup || startup.enabled == null) return;
    const shown = startup.enabled;
    startup = { ...startup, enabled, error: null };
    startupChangeFailed = false;
    void startupQueue.set('startup', enabled, shown);
  }

  // Taking an add-on out of the sidebar. Rust tells the shell, which drops the row.
  let confirming = $state<ConfigurableServiceId | null>(null);
  let removing = $state(false);
  let removeError = $state<{ message: string; retry: () => void } | null>(null);
  let moreServices: MoreServices | undefined = $state();

  async function removeService(serviceId: ConfigurableServiceId, signOut: boolean) {
    if (removing) return;
    removing = true;
    removeError = null;
    try {
      await invoke('remove_service', { serviceId, signOut });
      confirming = null;
      await tick();
      moreServices?.focus();
    } catch (cause) {
      removeError = { message: String(cause), retry: () => void removeService(serviceId, signOut) };
    } finally {
      removing = false;
    }
  }

  async function readStartupRegistration() {
    if (startupQueue.busy) return;
    let next: StartupRegistration;
    try {
      next = await invoke<StartupRegistration>('startup_registration');
    } catch {
      next = { enabled: null, error: 'Could not read startup registration. Reopen Settings to retry.' };
    }
    // A click while reading is newer than this answer.
    if (!startupQueue.busy) startup = next;
  }
</script>

{#snippet retry(message: string, load: () => void)}
  <div class="message-row">
    <p class="message error" role="alert">{message}</p>
    <Button variant="ghost" size="sm" onclick={load}>Try again</Button>
  </div>
{/snippet}

{#if open}
  <div class="pane">
    <div class="pane-inner">
      <h1 tabindex="-1" bind:this={heading}>Settings</h1>

      <section aria-labelledby="appearance-heading">
        <header>
          <h2 id="appearance-heading">Appearance</h2>
          <p>Colours for the rail, panes and {words.titleBar}. Service pages keep their own look.</p>
        </header>
        <div class="group appearance">
          <ThemePicker labelledby="appearance-heading" />
          <RailPositionPicker />
        </div>
      </section>

      <section aria-labelledby="windows-heading">
        <header>
          <h2 id="windows-heading">{words.startup}</h2>
          <p>{words.startupHelp}</p>
        </header>
        <div class="group">
          <div class="row">
            <div class="text">
              <Label for="close-to-tray">{words.closeToTray}</Label>
              <p id="close-to-tray-help">
                {#if tray && !tray.trayAvailable}
                  {words.trayUnavailable}
                {:else}
                  {words.closeToTrayHelp}
                {/if}
              </p>
            </div>
            <Switch id="close-to-tray" aria-describedby="close-to-tray-help"
              bind:checked={() => !!(tray?.trayAvailable && tray.closeToTray), (value) => setCloseToTray(value)}
              disabled={!tray?.trayAvailable} />
          </div>
          <div class="row">
            <div class="text">
              <Label for="start-in-tray">{words.startInTray}</Label>
              <p id="start-in-tray-help">{words.startInTrayHelp}</p>
            </div>
            <Switch id="start-in-tray" aria-describedby="start-in-tray-help"
              bind:checked={() => startup?.enabled === true, (value) => setStartupRegistration(value)}
              disabled={startup?.enabled == null} />
          </div>
          <div class="row">
            <div class="text">
              <Label for="taskbar-dot">{words.unreadDot}</Label>
              <p id="taskbar-dot-help">{words.unreadDotHelp}</p>
            </div>
            <Switch id="taskbar-dot" aria-describedby="taskbar-dot-help"
              bind:checked={() => tray?.taskbarDot === true, (value) => setTaskbarDot(value)}
              disabled={!tray} />
          </div>
        </div>
        {#if trayLoadFailed}
          {@render retry('Could not load the window setting.', loadTray)}
        {/if}
        {#if trayError}
          <p class="message error" role="alert">{trayError}</p>
        {/if}
        {#if startupChangeFailed}
          <div class="message-row">
            <p class="message error" role="alert">{words.startupChangeFailed}</p>
            <Button variant="ghost" size="sm" onclick={openStartupSettings}>{words.openStartupSettings}</Button>
          </div>
        {:else if startup?.error}
          <p class="message error" role="alert">{startup.error}</p>
        {/if}
      </section>

      <section aria-labelledby="privacy-heading">
        <header>
          <h2 id="privacy-heading">Privacy and security</h2>
          <p>{words.pinHelp}</p>
        </header>
        <div class="group">
          <div class="row">
            <div class="text">
              <span class="label">PIN</span>
              <p role="status">{pinChanged ? 'PIN changed.' : `You enter it each time ${APP_NAME} is locked.`}</p>
            </div>
            <Button bind:ref={changePinButton} variant="secondary" size="sm" disabled={changingPin}
              onclick={() => { changingPin = true; pinChanged = false; }}>Change PIN</Button>
          </div>
          {#if changingPin}
            <ChangePin done={() => closeChangePin(true)} cancel={() => closeChangePin(false)} />
          {/if}
          <div class="row">
            <div class="text">
              <span class="label keyed">Lock now <Keycaps keys={LOCK_KEYS} /></span>
              <p>Hides every service until you enter your PIN.</p>
            </div>
            <Button variant="secondary" size="sm" aria-keyshortcuts={words.lockAria} onclick={lockNow}>Lock now</Button>
          </div>
          <div class="row choices-row">
            <div class="text">
              <span class="label" id="auto-lock-label">Lock automatically</span>
              <p id="auto-lock-help">
                {words.autoLockHelp}
              </p>
            </div>
            <RadioGroup class="choices" aria-labelledby="auto-lock-label" aria-describedby="auto-lock-help"
              disabled={autoLock === undefined}
              bind:value={() => (autoLock === undefined ? '' : String(autoLock)), (value) => setAutoLock(value)}>
              {#each AUTO_LOCK as { minutes, label } (label)}
                <span class="choice">
                  <RadioGroupItem value={String(minutes)} id={`auto-lock-${minutes}`} />
                  <Label for={`auto-lock-${minutes}`}>{label}</Label>
                </span>
              {/each}
            </RadioGroup>
          </div>
        </div>
        {#if lockError}
          {@render retry(`Could not lock ${APP_NAME}.`, lockNow)}
        {/if}
        {#if autoLockLoadFailed}
          {@render retry('Could not load the lock setting.', loadAutoLock)}
        {/if}
        {#if autoLockError}
          <p class="message error" role="alert">{autoLockError}</p>
        {/if}
      </section>

      <section aria-labelledby="dnd-heading">
        <header>
          <h2 id="dnd-heading">Do not disturb</h2>
          <p>Holds back desktop alerts. Badges still count, and one alert at the end says which services had something new.</p>
        </header>
        <div class="group">
          <div class="row choices-row">
            <p class="label" role="status">{dnd.current.on ? `On ${dndUntil(dnd.current)}` : 'Off'}</p>
            <DndControls size={176} visible={open} />
          </div>
          <div class="row">
            <div class="text">
              <Label for="dnd-mute">Also mute sounds inside services</Label>
              <p id="dnd-mute-help">Silences everything a service plays while Do not disturb is on, including calls.</p>
            </div>
            <Switch id="dnd-mute" aria-describedby="dnd-mute-help"
              bind:checked={() => dnd.current.muteServices, (value) => setMuteServices(value)} />
          </div>
        </div>
        {#if muteError}
          <p class="message error" role="alert">{muteError}</p>
        {/if}
      </section>

      <section aria-labelledby="services-heading" class="services">
        <header>
          <h2 id="services-heading">Services</h2>
          <p>{words.servicesHelp}</p>
        </header>
        <div class="group">
          <div class="service-row columns" aria-hidden="true">
            <span>Service</span>
            <span>{words.loadAtStartup}</span>
            <span>Desktop alerts</span>
          </div>
          {#each configurable as service (service.id)}
            {@const id = service.id}
            <div class="service-row">
              <span class="service-name">
                <img src={serviceIcon(id)} alt="" width="20" height="20" />
                {service.name}
                {#if addons.some((addon) => addon.id === id) && confirming !== id}
                  <span class="remove">
                    <Button variant="ghost" size="xs" aria-label={`Remove ${service.account.defaultName}`} disabled={removing}
                      onclick={() => { confirming = id; removeError = null; }}>Remove</Button>
                  </span>
                {/if}
              </span>
              <span class="service-option">
                <span class="option-label" aria-hidden="true">{words.loadAtStartup}</span>
                <Switch aria-label={`${service.name}, ${words.loadAtStartup}`}
                  bind:checked={() => tray?.preloadChats.includes(id) ?? false, (value) => setPreloadChat(id, value)}
                  disabled={!tray} />
              </span>
              <span class="service-option">
                <span class="option-label" aria-hidden="true">Desktop alerts</span>
                <Switch aria-label={`${service.name}, Desktop alerts`}
                  bind:checked={() => !!alerts[id], (value) => setDesktopAlert(id, value)}
                  disabled={loadingAlerts} />
              </span>
              {#if confirming === id}
                <RemoveService name={service.account.defaultName} accounts={service.account.count} busy={removing}
                  remove={(signOut) => removeService(id, signOut)} cancel={() => (confirming = null)} />
              {/if}
            </div>
          {/each}
        </div>
        {#if removeError}
          {@render retry(removeError.message, removeError.retry)}
        {/if}
        {#if preloadError}
          <p class="message error" role="alert">{preloadError}</p>
        {/if}
        {#if alertsBlocked && Object.values(alerts).some(Boolean)}
          <div class="message-row">
            <p class="message">{words.alertsBlocked}</p>
            <Button variant="ghost" size="sm" onclick={() => void invoke('open_alert_settings').catch(() => {})}>Open Notifications</Button>
          </div>
        {/if}
        {#if alertLoadFailed}
          {@render retry('Could not load desktop alert settings.', loadAlerts)}
        {/if}
        {#if alertError}
          <p class="message error" role="alert">{alertError}</p>
        {/if}
        <div class="group previews">
          <div class="row">
            <div class="text">
              <Label for="alert-previews">Show sender and message in alerts</Label>
              <p id="alert-previews-help">
                {words.previewsHelp}
              </p>
            </div>
            <Switch id="alert-previews" aria-describedby="alert-previews-help"
              bind:checked={() => previews === true, (value) => setPreviews(value)}
              disabled={previews === undefined} />
          </div>
        </div>
        {#if previewLoadFailed}
          {@render retry('Could not load the message preview setting.', loadPreviews)}
        {/if}
        {#if previewError}
          <p class="message error" role="alert">{previewError}</p>
        {/if}
        {#if unconfigurable.length}
          <p class="message">{unconfigurable.join(' and ')} has no options yet.</p>
        {/if}
        <MoreServices {addons} bind:this={moreServices} />
      </section>

      <Accounts {services} />

      <SleepSettings {services} />

      <section aria-labelledby="about-heading" class="about-section">
        <header>
          <h2 id="about-heading">About</h2>
        </header>
        <div class="group about">
          <div class="wordmark">
            <OrioleMark size={32} class="about-mark" />
            <div>
              <p class="app-name">{APP_NAME}</p>
              {#if version}<p class="version">Version {version}</p>{/if}
              <p class="version">{lastChecked}</p>
            </div>
          </div>
          <UpdateCheck />
          <p>{TAGLINE}</p>
          <p>Formerly Messaging.</p>
          <ReportProblem />
          <SupportLine />
        </div>
      </section>
    </div>
  </div>
{/if}

<style>
  .pane {
    position: absolute;
    inset: 0;
    overflow: auto;
    scrollbar-width: thin;
    /* Space for the scrollbar is kept, so content never jumps sideways when it appears. */
    scrollbar-gutter: stable;
    background: var(--background);
    container-type: inline-size;
  }
  .pane-inner {
    width: min(100%, var(--pane-width));
    margin-inline: auto;
    padding: 40px clamp(20px, 5vw, 48px) 48px;
  }
  h1 {
    margin: 0 0 28px;
    font-family: var(--font-display);
    font-size: var(--text-title);
    font-weight: 600;
    letter-spacing: -0.02em;
    line-height: 1.2;
    text-wrap: balance;
  }
  h1:focus, .pane :global(h2:focus) { outline: none; }
  .pane :global(section) { scroll-margin-top: 24px; }
  section + section, section.about-section { margin-top: 32px; }
  header { margin-bottom: 10px; }
  h2 {
    margin: 0;
    font-size: var(--text-heading);
    font-weight: 600;
    line-height: 1.2;
    text-wrap: balance;
  }
  header p, .text p, .message, .about p {
    margin: 2px 0 0;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
  }
  header p, .text p {
    max-width: 65ch;
    text-wrap: pretty;
  }
  .message { margin-top: 8px; }
  .message-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    margin-top: 4px;
  }
  .message-row .message { margin-top: 0; }
  .error { color: var(--destructive); }

  .group {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
  }

  .appearance { padding: 12px; }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 56px;
    padding: 10px 16px;
  }
  .row + .row, .service-row + .service-row { border-top: 1px solid var(--border); }
  .text { min-width: 0; }
  .text :global(label), .label { font-size: var(--text-body); font-weight: 500; }
  .row > .label { margin: 0; }
  .keyed { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; }
  /* A question with its answers listed under it. */
  .choices-row { flex-direction: column; align-items: stretch; gap: 10px; }
  .choices-row :global(.choices) {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 6px 16px;
  }
  .choice {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 24px;
  }
  .choice :global(label) { font-weight: 400; }

  .service-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) repeat(2, 128px);
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 8px 16px;
  }
  .columns {
    min-height: 40px;
    border-radius: calc(var(--radius) - 1px) calc(var(--radius) - 1px) 0 0;
    background: var(--accent);
    color: var(--muted-foreground);
    font-size: var(--text-caption);
    font-weight: 600;
  }
  .columns span:not(:first-child) { text-align: center; }
  .service-name {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .service-name img { flex: none; width: 20px; height: 20px; }
  .remove { margin-inline-start: auto; color: var(--muted-foreground); font-weight: 400; }
  .service-option {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 16px;
  }
  .option-label { display: none; }

  .previews { margin-top: 12px; }

  .about { padding: 16px; }
  .wordmark {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
  }
  .wordmark :global(.about-mark) { color: var(--primary); }
  .about .app-name {
    margin: 0;
    color: var(--foreground);
    font-family: var(--font-display);
    font-size: var(--text-wordmark);
    font-weight: 600;
    letter-spacing: -0.02em;
    line-height: 1.2;
  }
  .about .version, .about .version + .version { margin: 0; font-variant-numeric: tabular-nums; }
  .about p + p { margin-top: 4px; }

  /* Narrow windows: stack each service's switches under its name. */
  @container (max-width: 560px) {
    .pane-inner { padding-block: 24px; }
    .columns { display: none; }
    .columns + .service-row { border-top: 0; }
    .service-row { grid-template-columns: minmax(0, 1fr); padding-block: 12px; }
    .service-name { font-weight: 600; }
    .service-option { justify-content: space-between; padding-inline-start: 30px; }
    .option-label { display: inline; color: var(--muted-foreground); font-size: var(--text-secondary); }
  }

  @media (forced-colors: active) {
    .group { border-color: CanvasText; }
  }
</style>

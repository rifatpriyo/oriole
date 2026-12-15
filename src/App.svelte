<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { onMount, tick, untrack } from 'svelte';
  import { fade } from 'svelte/transition';
  import { landing, type AccountTarget } from '$lib/accounts.svelte';
  import { APP_NAME } from '$lib/brand';
  import { dial, palette, support, type Card } from '$lib/cards.svelte';
  import DndCard from '$lib/components/dnd/DndCard.svelte';
  import HistoryPanel from '$lib/components/history/HistoryPanel.svelte';
  import LockScreen from '$lib/components/lock/LockScreen.svelte';
  import CommandPalette from '$lib/components/search/CommandPalette.svelte';
  import ContentArea from '$lib/components/shell/ContentArea.svelte';
  import DownloadToast from '$lib/components/shell/DownloadToast.svelte';
  import ErrorNotice from '$lib/components/shell/ErrorNotice.svelte';
  import FindBar from '$lib/components/shell/FindBar.svelte';
  import Downloads from '$lib/components/downloads/Downloads.svelte';
  import ServiceRail from '$lib/components/shell/ServiceRail.svelte';
  import TitleBar from '$lib/components/shell/TitleBar.svelte';
  import Welcome from '$lib/components/shell/Welcome.svelte';
  import Settings from '$lib/components/settings/Settings.svelte';
  import { Button } from '$lib/components/ui/button';
  import SupportPopover from '$lib/components/support/SupportPopover.svelte';
  import UpdateDialog from '$lib/components/updates/UpdateDialog.svelte';
  import { dnd } from '$lib/dnd.svelte';
  import { findKey } from '$lib/find';
  import { find } from '$lib/find.svelte';
  import { history } from '$lib/history.svelte';
  import { lock } from '$lib/lock.svelte';
  import { easeOut } from '$lib/motion';
  import { paletteItems, type PaletteAction, type PaletteItem } from '$lib/palette';
  import {
    baseService,
    type Addon, type Download, type Overlay, type Selection, type Service, type ServiceId, type ServiceMenuChoice,
  } from '$lib/shell';
  import { railPosition } from '$lib/rail.svelte';
  import { isLockKey } from '$lib/shortcuts';
  import { theme } from '$lib/theme.svelte';
  import { updates, type PopupChoice } from '$lib/updates.svelte';

  type ShellState = { selection: Selection; services: Service[]; addons: Addon[] };
  /** What a menu at the top of the screen asks for, on a Mac (menu_bar.rs). */
  type MenuCommand = 'settings' | 'search' | 'find' | 'next' | 'previous';
  type UnreadUpdate = { serviceId: ServiceId; count: string | null };

  let content: ContentArea | undefined = $state();
  let rail: ServiceRail | undefined = $state();
  let titleBar: TitleBar | undefined = $state();
  let services = $state<Service[]>([]);
  let addons = $state<Addon[]>([]);
  // The service added last, whose rail tile appears with a small animation.
  let added = $state<ServiceId | null>(null);
  let selection = $state<Selection>({ active: null, settingsOpen: false, downloadsOpen: false, historyOpen: false, error: null });
  // What the title bar names after "oriole", as the Windows caption does.
  let titlePane = $derived(
    !lock.shellVisible ? null
      : selection.settingsOpen ? 'Settings'
      : selection.downloadsOpen ? 'Downloads'
      : selection.historyOpen ? 'Notifications'
      : (services.find((service) => service.id === selection.active)?.name ?? null),
  );
  let pendingOverlay = $state<{ overlay: Overlay; open: boolean } | null>(null);
  let opening = $state<Service | null>(null);
  // The service whose icon is filling with colour. Set only for a first load, and
  // cleared once both the fill and the load are done.
  let filling = $state<ServiceId | null>(null);
  // An error shown above the page, with the action that failed so it can be retried.
  let error = $state<{ message: string; retry?: () => void } | null>(null);

  function fail(message: string, retry?: () => void) {
    error = { message, retry: retry && (() => { error = null; retry(); }) };
  }
  let unread = $state<Partial<Record<ServiceId, string | null>>>({});
  let downloads = $state<Download[]>([]);
  let activeDownloads = $derived(downloads.filter((item) => item.state === 'saving').length);
  let toast = $state<Download | null>(null);

  // The service whose page is on screen. Find searches this one.
  let visible = $derived(
    lock.phase !== 'open' || selection.settingsOpen || selection.downloadsOpen || selection.historyOpen
      ? null : selection.active,
  );
  // The bar already names a service that is opening while the last one's page is still there.
  let searched = $derived(services.find((service) => service.id === (opening?.id ?? visible)));

  $effect(() => {
    const service = visible;
    untrack(() => find.follow(service));
  });

  // The history panel sits beside the service. Without room for both, it covers the service.
  const PANEL_WIDTH = 360;
  const PAGE_MIN_WIDTH = 420;
  let contentWidth = $state(0);
  let narrow = $derived(contentWidth > 0 && contentWidth - PANEL_WIDTH < PAGE_MIN_WIDTH);
  let covering = $derived(history.open && narrow);

  // A native page would stay in front of a panel that covers it, so Rust hides
  // it. Settings and Downloads are drawn here, and need nothing hidden.
  let coverAsked: boolean | undefined;
  $effect(() => {
    const cover = covering && !selection.settingsOpen && !selection.downloadsOpen;
    // Asking now would take a service that is still opening out of the queue.
    if (lock.phase !== 'open' || opening || pendingOverlay) return;
    if (cover === selection.historyOpen) coverAsked = cover;
    else if (cover !== coverAsked) {
      coverAsked = cover;
      untrack(() => void showOverlay('history', cover));
    }
  });

  function overlayOpen(overlay: Overlay) {
    if (pendingOverlay) return pendingOverlay.open && pendingOverlay.overlay === overlay;
    return selection[`${overlay}Open` as const];
  }

  function updateDownloads(next: Download[]) {
    const previous = new Map(downloads.map((item) => [item.id, item.state]));
    downloads = next;
    // Newest first, so the first transition is the most recent finish.
    const done = next.find((item) => item.state !== 'saving' && previous.get(item.id) === 'saving');
    if (done) showToast(done);
  }

  /** A service or an account was added, removed or renamed. Rust has already dropped a removed one from its selection. */
  function updateServices(next: Service[]) {
    const has = (id: ServiceId | null) => next.some((service) => service.id === id);
    added = next.find((service) => !services.some((old) => old.id === service.id))?.id ?? added;
    services = next;
    addons = addons.map((addon) => ({ ...addon, added: has(addon.id) }));
    if (selection.active && !has(selection.active)) selection = { ...selection, active: null };
    if (filling && !has(filling)) filling = null;
  }

  function showToast(item: Download) {
    toast = item;
  }

  function dismissToast() {
    toast = null;
  }

  async function openToast(item: Download) {
    dismissToast();
    if (item.state === 'failed') {
      if (!overlayOpen('downloads')) void showOverlay('downloads', true);
      return;
    }
    try {
      await invoke('open_download', { id: item.id });
    } catch (cause) {
      fail(String(cause), () => void openToast(item));
    }
  }

  // The native session outlives a reload of the local shell during development.
  const requestKey = 'service-request-id';
  let latestRequest = Number(sessionStorage.getItem(requestKey) ?? 0);

  function nextRequest() {
    const request = ++latestRequest;
    sessionStorage.setItem(requestKey, String(request));
    return request;
  }

  onMount(() => {
    let disposed = false;
    const cleanup: (() => void)[] = [theme.start(), railPosition.start(), lock.start(), dnd.start(), find.start(), history.start(), updates.start(() => (updateWaiting = true))];

    function track(unlisten: () => void) {
      if (disposed) unlisten();
      else cleanup.push(unlisten);
    }

    const ready = invoke<ShellState>('shell_state').then((state) => {
      if (disposed) return;
      services = state.services;
      addons = state.addons;
      selection = state.selection;
    }).catch(() => {
      // The native session survives a reload of the shell, so reloading is a safe retry.
      if (!disposed) fail('Could not load your services.', () => location.reload());
    });

    async function subscribe() {
      const shell = getCurrentWebview();
      track(await shell.listen<ServiceId>('desktop-alert-open', async ({ payload }) => {
        await ready;
        const service = services.find((item) => item.id === payload);
        if (disposed || !service) return;
        // The service opens behind the update popup or a card, which makes way for it.
        if (updates.popup && !updates.underway) closeUpdate('dismiss', false);
        leaveCard();
        // Clicked while the lock screen clears: it opens right after.
        if (lock.phase === 'open') void activate(service);
        else lock.resume = service.id;
      }));
      track(await shell.listen<Service[]>('services-changed', async ({ payload }) => {
        await ready;
        if (!disposed) updateServices(payload);
      }));
      track(await shell.listen<ServiceMenuChoice>('service-menu', ({ payload }) => {
        if (!disposed && lock.phase === 'open') void serviceMenu(payload);
      }));
      track(await shell.listen<UnreadUpdate>('unread-count', ({ payload }) => {
        if (!disposed) unread[payload.serviceId] = payload.count;
      }));
      track(await shell.listen<Download[]>('downloads-changed', ({ payload }) => {
        if (!disposed) updateDownloads(payload);
      }));
      track(await shell.listen('open-update-check', async () => {
        await ready;
        if (disposed) return;
        if (lock.phase === 'open') void openUpdateCheck();
        else updateCheckWaiting = true;
      }));
      // Esc was pressed while the keyboard was still in a service's page.
      track(await shell.listen('card-close', () => {
        if (!disposed) palette.open ? palette.hide() : support.hide();
      }));
      track(await shell.listen<MenuCommand>('menu-command', ({ payload }) => {
        if (!disposed && lock.phase === 'open') menuCommand(payload);
      }));
      if (!disposed) downloads = await invoke<Download[]>('list_downloads');
      if (!disposed) await invoke('sync_unread');
    }

    void subscribe().catch(() => {
      if (!disposed) console.error('Could not subscribe to desktop updates.');
    });

    return () => {
      disposed = true;
      cleanup.forEach((unlisten) => unlisten());
    };
  });

  // Moving the rail to the opposite side moves the content area without resizing
  // it, which no observer reports. The native page must still follow.
  $effect(() => {
    void railPosition.current;
    void tick().then(() => content?.report());
  });

  // Check for updates was chosen while oriole was locked.
  let updateCheckWaiting = false;

  // Rust closed everything when it locked, so the shell forgets what was open
  // and ignores any answer still on its way.
  $effect(() => {
    if (lock.phase !== 'locked') return;
    untrack(() => {
      nextRequest();
      selection = { active: null, settingsOpen: false, downloadsOpen: false, historyOpen: false, error: null };
      pendingOverlay = null;
      opening = null;
      filling = null;
      // Failing to load the services still matters after unlocking.
      if (services.length) error = null;
      toast = null;
      find.reset();
      history.reset();
      updates.reset();
      cards.forEach((card) => card.reset());
      back = null;
      next = null;
      landing.target = null;
      landing.section = null;
      updateWaiting = false;
      updateLeaving = false;
    });
  });

  // Rust sends no history while oriole is locked.
  $effect(() => {
    if (lock.phase === 'open') untrack(() => history.load());
  });

  /** The lock screen has cleared, so native pages may come to the front again. */
  async function afterUnlock() {
    const session = lock.session;
    void invoke('reveal_after_unlock').catch((cause) => console.error('Could not show the pop-up windows again:', cause));
    const service = services.find((item) => item.id === lock.resume);
    if (service) await activate(service);
    if (session !== lock.session) return;
    lock.resume = null;
    if (updateCheckWaiting) {
      updateCheckWaiting = false;
      await openUpdateCheck();
    }
  }

  async function activate(service: Service) {
    const bounds = content?.getBounds();
    if (!bounds) {
      fail(`Could not open ${service.name}.`, () => void activate(service));
      return;
    }

    const requestId = nextRequest();
    pendingOverlay = null;
    opening = service;
    // A second click on the same service keeps its fill going.
    if (filling !== service.id) filling = null;
    error = null;
    // If this can't be answered, open the service without the fill.
    const loaded = await invoke<boolean>('is_service_loaded', { serviceId: service.id }).catch(() => true);
    if (requestId !== latestRequest) return;
    if (!loaded) filling = service.id;
    try {
      const result = await invoke<Selection>('activate_service', {
        serviceId: service.id,
        requestId,
        bounds,
      });
      if (requestId === latestRequest) {
        // Choosing a service uncovers it. Beside it, the panel stays.
        if (covering && !result.error) history.close();
        selection = result;
        if (result.error) {
          filling = null;
          fail(result.error, () => void activate(service));
        }
      }
    } catch (cause) {
      if (requestId === latestRequest) {
        filling = null;
        fail(cause instanceof Error ? cause.message : String(cause), () => void activate(service));
      }
    } finally {
      if (requestId === latestRequest) opening = null;
    }
  }

  /** Carries out what was chosen in the menu on a service's tile. */
  async function serviceMenu({ account, action }: ServiceMenuChoice) {
    if (action === 'add') return void addAccount(account);
    if (action === 'rename') return void openAccount({ account, focus: 'name' });
    if (action === 'remove') return void openAccount({ account, focus: 'remove' });
    try {
      await invoke('set_account_outlook', { account, kind: action });
    } catch (cause) {
      fail(String(cause), () => void serviceMenu({ account, action }));
      return;
    }
    // Its page has closed. If it was on screen, it opens again at the other address.
    const service = services.find(({ id }) => id === account);
    if (service && selection.active === account && !selection.settingsOpen && !selection.downloadsOpen) await activate(service);
  }

  /** Another account of the same service. Its tile appears, and it opens on its sign-in page. */
  async function addAccount(account: ServiceId) {
    try {
      const id = await invoke<ServiceId>('add_account', { serviceId: baseService(account) });
      // The answer can come before the event that brings the new list.
      if (!services.some((service) => service.id === id)) updateServices((await invoke<ShellState>('shell_state')).services);
      const service = services.find((service) => service.id === id);
      if (service && lock.phase === 'open') await activate(service);
    } catch (cause) {
      if (lock.phase === 'open') fail(String(cause), () => void addAccount(account));
    }
  }

  /** Opens Settings at an account's row. */
  async function openAccount(target: AccountTarget) {
    landing.target = target;
    if (!overlayOpen('settings')) await showOverlay('settings', true);
    if (!overlayOpen('settings')) landing.target = null;
  }

  async function showOverlay(overlay: Overlay, open: boolean) {
    const name = { settings: 'Settings', downloads: 'Downloads', history: 'Notifications' }[overlay];
    const bounds = content?.getBounds();
    if (!bounds) {
      fail(`Could not ${open ? 'open' : 'close'} ${name}.`, () => void showOverlay(overlay, open));
      return;
    }

    const requestId = nextRequest();
    opening = null;
    filling = null;
    pendingOverlay = { overlay, open };
    error = null;
    const command = `set_${overlay}_open`;
    try {
      const result = await invoke<Selection>(command, { open, requestId, bounds });
      if (requestId !== latestRequest) return;
      if (overlay !== 'history' && covering && !result.error) history.close();
      selection = result;
      if (result.error) fail(result.error, () => void showOverlay(overlay, open));
      if (overlay !== 'history' && !result.settingsOpen && !result.downloadsOpen && !result.active) {
        await tick();
        if (requestId === latestRequest) {
          if (overlay === 'settings') rail?.focusSettings();
          else rail?.focusDownloads();
        }
      }
    } catch (cause) {
      if (requestId === latestRequest) fail(String(cause), () => void showOverlay(overlay, open));
    } finally {
      if (requestId === latestRequest) pendingOverlay = null;
    }
  }

  /** A notification in the history was chosen. Rust marks it read and says which service it came from. */
  async function openFromHistory(id: number) {
    let serviceId: ServiceId;
    try {
      serviceId = await invoke<ServiceId>('open_from_history', { id });
    } catch (cause) {
      // Locking in the meantime is no mistake to report.
      if (lock.phase === 'open') fail(String(cause));
      return;
    }
    const service = services.find((item) => item.id === serviceId);
    if (!service) return;
    // A panel that covers the service leaves once the service is there.
    if (!covering) history.close();
    await activate(service);
  }

  // Check for updates in the tray menu.
  async function openUpdateCheck() {
    leaveCard();
    if (!overlayOpen('settings')) await showOverlay('settings', true);
    if (overlayOpen('settings')) void updates.check({ reveal: true });
  }

  // Rust says when the update popup may open (updates.rs). It waits here until
  // the lock screen has cleared.
  let updateWaiting = $state(false);
  /** Where the keyboard was before it opened. None: in the service's page. */
  let beforeUpdate: HTMLElement | null = null;
  let updateChoice: PopupChoice = 'later';

  /** The popup is fading out, or its page isn't back yet. */
  let updateLeaving = $state(false);

  $effect(() => {
    // A card that is open finishes first.
    if (!updateWaiting || lock.phase !== 'open' || card || updateLeaving) return;
    untrack(() => {
      updateWaiting = false;
      void showUpdate();
    });
  });

  async function showUpdate() {
    if (updates.popup) return;
    const focused = document.activeElement;
    beforeUpdate = document.hasFocus() && focused instanceof HTMLElement && focused !== document.body ? focused : null;
    await updates.show();
  }

  function openUpdate() {
    if (updates.popup) return;
    if (card) return replace(showUpdate);
    void invoke('open_update_popup').catch((cause) => {
      if (lock.phase === 'open') fail(String(cause), openUpdate);
    });
  }

  function closeUpdate(choice: PopupChoice, goBack = true) {
    if (updates.underway || !updates.popup) return;
    updateChoice = choice;
    // Skipping takes the title bar's button away, so there is nothing to go back to.
    if (!goBack || (choice === 'skip' && beforeUpdate?.hasAttribute('data-update-button'))) beforeUpdate = null;
    updateLeaving = true;
    updates.hide(choice);
  }

  /** The popup has faded out. The page comes back, and then the keyboard. */
  async function afterUpdate() {
    if (lock.phase !== 'open') return;
    const follow = take();
    try {
      // What takes its place opens first, so the page stays hidden in between.
      await follow?.();
      await updates.finish(updateChoice);
    } catch (cause) {
      if (lock.phase === 'open') fail(String(cause), () => void afterUpdate());
      return;
    } finally {
      updateLeaving = false;
    }
    await tick();
    if (lock.phase !== 'open' || updates.popup || card) return;
    if (next) return void take()?.();
    if (beforeUpdate?.isConnected) beforeUpdate.focus({ preventScroll: true });
    else if (visible) focusPage();
    else if (selection.settingsOpen) rail?.focusSettings();
    beforeUpdate = null;
  }

  function focusPage() {
    if (visible) void invoke('focus_service', { serviceId: visible }).catch(() => {});
  }

  // The cards that lie over everything (cards.svelte.ts). There is one at a time,
  // and the update popup counts as one.
  const cards: Card[] = [palette, support, dial];
  /** The one that is there, from asking for it until the page is back. */
  let card = $derived(cards.find(({ busy }) => busy));
  /** Nothing in the shell can be used under a card. */
  let covered = $derived(updates.popup !== null || cards.some(({ covers }) => covers));
  /** Where the keyboard goes once the card has gone. */
  let back: (() => void) | null = null;
  /** What was chosen on the card, or the card that replaces it. It runs once the card has faded out, before the page is back. */
  let next: (() => Promise<unknown> | void) | null = null;

  function take() {
    const follow = next;
    next = null;
    return follow;
  }

  async function showCard(which: Card, goBack: () => void) {
    back = goBack;
    try {
      await which.show();
    } catch (cause) {
      if (lock.phase === 'open') fail(String(cause), () => openCard(which, goBack));
    }
  }

  /** Opens a card over whatever is there. A pane under it stays open. */
  function openCard(which: Card, goBack: () => void) {
    if (lock.phase !== 'open' || updates.underway || which.busy) return;
    replace(() => showCard(which, goBack));
  }

  /** Runs `open` once the card or the popup that is there has made way. */
  function replace(open: () => Promise<unknown>) {
    if (updates.popup) {
      next = open;
      closeUpdate('dismiss', false);
    } else if (card || updateLeaving) {
      // It isn't drawn yet, so it can't make way.
      if (card?.asking) return;
      next = open;
      card?.hide();
    } else {
      void open();
    }
  }

  /** Something else opens, and takes the keyboard. */
  function leaveCard() {
    if (!card) return;
    back = null;
    card.hide();
  }

  // The page is hidden until the card has gone, so it doesn't count on the fade's end alone.
  $effect(() => {
    const leaving = cards.find((card) => card.leaving);
    if (!leaving) return;
    const timer = setTimeout(() => void afterCard(leaving), 1000);
    return () => clearTimeout(timer);
  });

  /** The card has faded out. The page comes back, and then the keyboard. */
  async function afterCard(which: Card, again = false) {
    if (lock.phase !== 'open' || !(which.leaving || again)) return;
    // From here on, what lay under it can be used, and take the keyboard.
    which.leaving = false;
    await tick();
    await take()?.();
    if (lock.phase !== 'open') return;
    try {
      await which.gone();
    } catch (cause) {
      if (lock.phase === 'open') fail(String(cause), () => void afterCard(which, true));
      return;
    }
    await tick();
    if (lock.phase !== 'open' || card || updates.popup) return;
    // Asked for while the page was on its way back.
    if (next) return void take()?.();
    back?.();
    back = null;
  }

  function openDial() {
    dnd.dialChosen = false;
    openCard(dial, () => rail?.focusDnd());
  }

  /** In the title bar, the button that opened a card closes it too. */
  function toggleDial() {
    if (dial.open) dnd.closeDial();
    else openDial();
  }

  function showSupport(start: typeof support.start) {
    support.start = start;
    return showCard(support, () => titleBar?.focusSupport());
  }

  function toggleSupport() {
    if (support.open) return support.hide();
    if (lock.phase === 'open' && !updates.underway && !support.busy) replace(() => showSupport('report'));
  }

  // Where the keyboard was when the search bar was pressed. Nowhere: in the
  // service's page, which has a window of its own. Pressing anything in the shell
  // takes the keyboard from there first, so a window that only just got it counts too.
  let shellFocusedAt = 0;
  let beforePress: Element | null = null;

  function pressSearch() {
    const fromPage = !document.hasFocus() || performance.now() - shellFocusedAt < 100;
    beforePress = fromPage ? null : document.activeElement;
  }

  function openPalette(withKeyboard: boolean) {
    if (palette.open) return palette.hide();
    const from = withKeyboard ? document.activeElement : beforePress;
    openCard(palette, () => {
      if (from instanceof HTMLElement && from !== document.body && from.isConnected) from.focus({ preventScroll: true });
      else focusPage();
    });
  }

  let commands = $derived(paletteItems({
    services,
    unread,
    current: visible,
    searchable: !opening && !filling,
    dnd: dnd.current,
    unseen: history.unseen,
    anyHistory: history.entries.length > 0,
    saving: activeDownloads,
    hasPin: lock.hasPin,
    update: updates.offered?.version ?? null,
    theme: theme.choice,
  }));

  /** The palette leaves first, then the choice is carried out. */
  function choose(item: PaletteItem) {
    // It may be leaving already, for something else.
    if (!palette.open) return;
    palette.remember(item.id);
    next = () => run(item.run);
    palette.hide();
  }

  /** Gives something a moment to finish, so the page comes back as it will stay. */
  const soon = (work: Promise<unknown>) => Promise.race([work, new Promise((done) => setTimeout(done, 300))]);

  /**
   * Carries out what was chosen in the palette, the way its button or menu does.
   * The keyboard goes back to where it was, unless something here takes it.
   */
  async function run(action: PaletteAction) {
    const report = (cause: unknown) => {
      if (lock.phase === 'open') fail(String(cause), () => void run(action));
    };
    switch (action.kind) {
      case 'service': {
        const service = services.find(({ id }) => id === action.id);
        if (!service) return;
        back = focusPage;
        return soon(activate(service));
      }
      case 'addAccount':
        back = focusPage;
        return soon(addAccount(action.id));
      case 'dial':
        dnd.dialChosen = false;
        return showCard(dial, () => rail?.focusDnd());
      case 'dnd':
        return dnd.turnOn(action.length).catch(report);
      case 'dndOff':
        return dnd.turnOff().catch(report);
      case 'find':
        // The page has to be on screen first.
        back = () => find.show();
        return;
      case 'history':
        if (!history.open) back = null;
        return history.show();
      case 'clearHistory':
        await history.clear();
        if (history.error) report(history.error);
        return;
      case 'downloads':
        if (overlayOpen('downloads')) return;
        back = null;
        return soon(showOverlay('downloads', true));
      case 'settings':
        landing.section = action.section;
        if (overlayOpen('settings')) {
          if (action.section) back = null;
          return;
        }
        back = null;
        return soon(showOverlay('settings', true));
      case 'theme':
        return theme.set(action.choice);
      case 'report':
      case 'coffee':
        return showSupport(action.kind);
      case 'lock':
        return lockNow();
      case 'update':
        return showUpdate();
      case 'checkUpdates': {
        // Settings takes the keyboard only as it opens.
        const goBack = overlayOpen('settings') ? back : null;
        await soon(openUpdateCheck());
        back = goBack;
        return;
      }
      case 'quit':
        return invoke('quit_app').catch(report);
    }
  }

  /** What the menu bar on a Mac asks for, the way its button or key does it. */
  function menuCommand(command: MenuCommand) {
    if (command === 'search') {
      pressSearch();
      openPalette(false);
    } else if (command === 'settings') {
      if (updates.popup || overlayOpen('settings')) return;
      leaveCard();
      void showOverlay('settings', true);
    } else if (card || updates.popup) {
      return;
    } else if (command === 'find') {
      find.show();
    } else if (find.open && visible) {
      find.go(command === 'next');
    }
  }

  /** As Lock now in Settings does. */
  function lockNow() {
    return invoke('lock_now').catch(() => {
      if (lock.phase === 'open') fail(`Could not lock ${APP_NAME}.`, () => void lockNow());
    });
  }

  function handleKeydown(event: KeyboardEvent) {
    if (isLockKey(event) && lock.shellVisible && lock.hasPin) {
      event.preventDefault();
      if (!event.repeat) void lockNow();
      return;
    }
    const action = findKey(event);
    if (card && !updates.popup) {
      // As under the update popup.
      if (action === 'open' || action === 'next' || action === 'previous') event.preventDefault();
      else if (event.key === 'Escape') {
        event.preventDefault();
        card.hide();
      }
      return;
    }
    if (updates.popup) {
      // Everything else lies under the popup.
      if (action === 'open' || action === 'next' || action === 'previous') event.preventDefault();
      else if (event.key === 'Escape') {
        event.preventDefault();
        closeUpdate('dismiss');
      }
      return;
    }
    if (action === 'open' || action === 'next' || action === 'previous') {
      // Also where there is nothing to search: the browser's own find must not open.
      event.preventDefault();
      if (action !== 'open') {
        if (find.open && visible) find.go(action === 'next');
      } else if (!event.repeat) find.show();
      return;
    }
    if (event.key !== 'Escape' || lock.phase !== 'open') return;
    // Esc inside a menu closes only the menu, not the pane behind it.
    const target = event.target instanceof Element ? event.target : null;
    if (event.defaultPrevented || target?.closest('[role="menu"], [data-slot="dropdown-menu-content"]')) return;
    const open = (['settings', 'downloads'] as const).find(overlayOpen);
    if (open) {
      event.preventDefault();
      void showOverlay(open, false);
    } else if (find.open && visible) {
      event.preventDefault();
      find.close();
    } else if (history.open) {
      event.preventDefault();
      history.close(true);
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} onfocus={() => (shellFocusedAt = performance.now())} />

<div class="window">
<TitleBar bind:this={titleBar} pane={titlePane} {pressSearch} openSearch={openPalette} {openUpdate} openDnd={toggleDial}
  openSupport={toggleSupport} />
<div class="stage">
{#if lock.shellVisible}
<!-- Fades in under the clearing lock screen, and can't be used until that has gone. -->
<div class="shell" inert={lock.phase !== 'open' || covered} in:fade={{ duration: 320, easing: easeOut }}>
  <ServiceRail
    bind:this={rail}
    {services}
    {added}
    active={selection.active ?? lock.resume}
    opening={opening?.id ?? null}
    {filling}
    {unread}
    settingsOpen={selection.settingsOpen}
    downloadsOpen={selection.downloadsOpen}
    {activeDownloads}
    select={activate}
    filled={(id) => { if (filling === id) filling = null; }}
    openDnd={openDial}
    toggleSettings={() => showOverlay('settings', !overlayOpen('settings'))}
    toggleDownloads={() => showOverlay('downloads', !overlayOpen('downloads'))}
  />
  <div class="workspace">
    <div class="notices">
      {#if error}
        <ErrorNotice message={error.message} retry={error.retry} dismiss={() => (error = null)} />
      {/if}
      {#if toast}
        <DownloadToast item={toast} act={openToast} dismiss={dismissToast} />
      {/if}
    </div>
    <ContentArea bind:this={content} bind:width={contentWidth} covered={covering}>
      {#snippet bar()}
        {#if find.open && visible && searched}
          <FindBar service={searched} loading={opening !== null && filling === opening.id} />
        {/if}
      {/snippet}
      {#snippet side()}
        {#if history.open}
          <HistoryPanel {services} covering={narrow} openEntry={openFromHistory} />
        {/if}
      {/snippet}
      <Settings open={selection.settingsOpen} {services} {addons} />
      <Downloads open={selection.downloadsOpen} {downloads} {services} {addons} />
      {#if !selection.settingsOpen && !selection.downloadsOpen && !selection.active && (!lock.resume || filling)}
        <Welcome {services} {opening} {filling} select={activate} />
      {/if}
    </ContentArea>
  </div>
</div>
{/if}
{#if palette.open}
  <CommandPalette items={commands} {choose} gone={() => void afterCard(palette)} />
{/if}
{#if support.open}
  <SupportPopover gone={() => void afterCard(support)} />
{/if}
{#if dial.open}
  <DndCard gone={() => void afterCard(dial)} />
{/if}
{#if updates.popup}
  <UpdateDialog update={updates.popup} choose={closeUpdate} gone={afterUpdate} />
{/if}
{#if lock.phase === 'locked' || lock.phase === 'revealing'}
  {#key lock.session}
    <LockScreen {services} done={afterUnlock} />
  {/key}
{:else if lock.phase === 'failed'}
  <div class="failed" role="alert">
    <p>Could not check whether {APP_NAME} is locked.</p>
    <Button variant="secondary" size="sm" onclick={() => location.reload()}>Try again</Button>
  </div>
{/if}
</div>
</div>

<style>
  .window {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    height: 100vh;
  }
  .stage {
    position: relative;
    display: grid;
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    min-height: 0;
    overflow: hidden;
  }
  .failed {
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 12px;
    padding: 20px;
    text-align: center;
  }
  .failed p { margin: 0; color: var(--muted-foreground); }
  .shell {
    display: grid;
    grid-template: 'rail main' minmax(0, 1fr) / var(--rail-width) minmax(0, 1fr);
    min-height: 0;
  }
  /* The rail stays first in the DOM on every side, so Tab order never changes. */
  :global(html[data-rail='right']) .shell {
    grid-template: 'main rail' minmax(0, 1fr) / minmax(0, 1fr) var(--rail-width);
  }
  :global(html[data-rail='top']) .shell {
    grid-template: 'rail' var(--rail-width) 'main' minmax(0, 1fr) / minmax(0, 1fr);
  }
  :global(html[data-rail='bottom']) .shell {
    grid-template: 'main' minmax(0, 1fr) 'rail' var(--rail-width) / minmax(0, 1fr);
  }
  .workspace {
    grid-area: main;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-width: 0;
    min-height: 0;
  }
  /* Notices sit above the content area and push the service page down.
     Their height is never animated, because each frame would resize the native webview. */
  .notices { grid-row: 1; min-width: 0; }
  .workspace :global(.content-area) { grid-row: 2; }
</style>

// Do not disturb as the shell sees it. Rust keeps the state, times it and
// holds back the alerts (dnd.rs). This file follows it and passes choices on.
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import type { DndLength, DndState } from './dnd';
import { everySecond } from './everySecond';
import { windowShown } from './windowShown.svelte';

class Dnd {
  current = $state<DndState>({
    on: false, until: null, startedAt: null, untilLabel: null, muteServices: true, lastMinutes: 60,
  });
  /** Counts each time it turns on or off while oriole runs, so only those are animated. */
  changes = $state(0);
  /** The time everything counts down with, so it all moves together. It stands still while nobody can see it. */
  now = $state(Date.now());

  /** Whether the dial's card is drawn. */
  dialOpen = $state(false);
  /** From asking for the card until it has gone and the service page is back. */
  dialBusy = $state(false);
  /** Whether the card is fading out. */
  dialLeaving = $state(false);
  /** Whether the card leaves because something was chosen on it. */
  dialChosen = false;
  /** Locking outdates an answer that is still on its way. */
  #dial = 0;

  /** Loads the state and follows it. Returns a cleanup. */
  start() {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        let heard = false;
        const stop = await getCurrentWebview().listen<DndState>('dnd-changed', ({ payload }) => {
          heard = true;
          if (payload.on !== this.current.on) this.changes += 1;
          this.#show(payload);
        });
        if (disposed) return stop();
        unlisten = stop;
        const state = await invoke<DndState>('dnd_state');
        // An event that arrived first is newer than this answer.
        if (!disposed && !heard) this.#show(state);
      } catch (cause) {
        console.error('Could not read Do not disturb:', cause);
      }
    })();
    const stopWindow = windowShown.start();
    const stopClock = $effect.root(() => {
      $effect(() => {
        if (!windowShown.current || !this.current.on || this.current.until === null) return;
        return everySecond((now) => (this.now = now));
      });
    });
    return () => {
      disposed = true;
      unlisten?.();
      stopWindow();
      stopClock();
    };
  }

  #show(state: DndState) {
    // Together, so the new end is never measured from an old time.
    this.now = Date.now();
    this.current = state;
  }

  turnOn(minutes: DndLength) {
    return invoke<void>('set_dnd', { minutes });
  }

  turnOff() {
    return invoke<void>('dnd_off');
  }

  extend(minutes: 15 | 60) {
    return invoke<void>('dnd_extend', { minutes });
  }

  /** Asks Rust to hide the service page, then draws the dial where it was. */
  async openDial() {
    if (this.dialBusy) return;
    const mine = ++this.#dial;
    this.dialBusy = true;
    this.dialChosen = false;
    try {
      await invoke('set_dnd_dial_open', { open: true });
      if (mine === this.#dial) this.dialOpen = true;
    } catch (cause) {
      if (mine !== this.#dial) return;
      this.dialBusy = false;
      throw cause;
    }
  }

  /** The card starts to leave. `dialGone` is for when it has gone. */
  closeDial(chosen = false) {
    if (!this.dialOpen) return;
    this.dialChosen = chosen;
    this.dialLeaving = true;
    this.dialOpen = false;
  }

  /** The card has gone: the service page may come back. */
  async dialGone() {
    const mine = this.#dial;
    this.dialLeaving = false;
    try {
      await invoke('set_dnd_dial_open', { open: false });
    } finally {
      if (mine === this.#dial) this.dialBusy = false;
    }
  }

  /** oriole locked, which closed the dial. */
  resetDial() {
    this.#dial += 1;
    this.dialLeaving = false;
    this.dialOpen = false;
    this.dialBusy = false;
  }
}

export const dnd = new Dnd();

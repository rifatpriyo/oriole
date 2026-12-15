// Do not disturb as the shell sees it. Rust keeps the state, times it and
// holds back the alerts (dnd.rs). This file follows it and passes choices on.
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { dial } from './cards.svelte';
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

  /** Whether the dial's card leaves because something was chosen on it. */
  dialChosen = false;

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

  /** The dial's card starts to leave. */
  closeDial(chosen = false) {
    if (!dial.open) return;
    this.dialChosen = chosen;
    dial.hide();
  }
}

export const dnd = new Dnd();

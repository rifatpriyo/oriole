// Do not disturb as the shell sees it. Rust keeps the state, times it and
// holds back the alerts (dnd.rs). This file follows it and passes choices on.
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import type { DndLength, DndState } from './dnd';

class Dnd {
  current = $state<DndState>({ on: false, until: null, startedAt: null, untilLabel: null, muteServices: true });
  /** Counts each time it turns on or off while oriole runs, so only those are animated. */
  changes = $state(0);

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
          this.current = payload;
        });
        if (disposed) return stop();
        unlisten = stop;
        const state = await invoke<DndState>('dnd_state');
        // An event that arrived first is newer than this answer.
        if (!disposed && !heard) this.current = state;
      } catch (cause) {
        console.error('Could not read Do not disturb:', cause);
      }
    })();
    return () => {
      disposed = true;
      unlisten?.();
    };
  }

  turnOn(minutes: DndLength) {
    return invoke<void>('set_dnd', { minutes });
  }

  turnOff() {
    return invoke<void>('dnd_off');
  }
}

export const dnd = new Dnd();

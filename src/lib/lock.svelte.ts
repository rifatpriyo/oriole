// The PIN lock as the shell sees it. Rust decides whether oriole is locked and
// hides the services (lock.rs). This file only follows it and paces what is drawn.
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import type { Attempt } from './pin';
import type { ServiceId } from './shell';

type LockState = {
  hasPin: boolean;
  /** Also true while there is no PIN yet. */
  locked: boolean;
  waitMs: number | null;
  waitTotalMs: number | null;
  resetIncomplete: boolean;
};

/**
 * loading: Rust hasn't answered, so nothing is drawn.
 * locked: only the lock screen.
 * revealing: unlocked, and the lock screen is fading out over the shell.
 * open: only the shell.
 */
type Phase = 'loading' | 'failed' | 'locked' | 'revealing' | 'open';

class Lock {
  phase = $state<Phase>('loading');
  hasPin = $state(false);
  /** A reset could not remove every sign-in yet. */
  resetIncomplete = $state(false);
  /** When the wait after too many wrong PINs ends, and how long all of it is. */
  wait = $state<{ until: number; total: number } | null>(null);
  /** The service to open once the lock screen has cleared. */
  resume = $state<ServiceId | null>(null);
  /** Counts locks, so each one draws a fresh lock screen. */
  session = $state(0);
  /** The first lock screen since oriole started plays the longer entrance. */
  first = true;

  /** The shell exists from the moment the lock screen starts to clear. */
  shellVisible = $derived(this.phase === 'revealing' || this.phase === 'open');

  // While this shell unlocks, its own answer drives the screen, not the event.
  #unlocking = false;

  /** Loads the state and follows it. Returns a cleanup. */
  start() {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        let heard = false;
        const stop = await getCurrentWebview().listen<LockState>('lock-changed', ({ payload }) => {
          heard = true;
          this.#follow(payload);
        });
        if (disposed) return stop();
        unlisten = stop;
        const state = await invoke<LockState>('lock_state');
        // An event that arrived first is newer than this answer.
        if (!disposed && !heard) this.#follow(state);
      } catch {
        if (!disposed && this.phase === 'loading') this.phase = 'failed';
      }
    })();
    return () => {
      disposed = true;
      unlisten?.();
    };
  }

  #follow(state: LockState) {
    this.hasPin = state.hasPin;
    this.resetIncomplete = state.resetIncomplete;
    this.setWait(state.waitMs, state.waitTotalMs);
    if (state.locked) {
      // Locking again during the success animation starts a new lock screen.
      if (this.phase === 'locked' && !this.#unlocking) return;
      this.#unlocking = false;
      this.resume = null;
      this.session += 1;
      this.#show('locked');
    } else if (!this.#unlocking && this.phase !== 'revealing') {
      this.#show('open');
    }
  }

  #show(phase: Phase) {
    this.phase = phase;
    document.documentElement.dataset.locked = String(!this.shellVisible);
  }

  setWait(ms: number | null, total: number | null = ms) {
    this.wait = ms ? { until: Date.now() + ms, total: total ?? ms } : null;
  }

  /** Asks Rust to unlock. The lock screen then plays its animation and calls `reveal`. */
  async unlock(pin: string): Promise<Attempt> {
    this.#unlocking = true;
    let ok = false;
    try {
      const attempt = await invoke<Attempt & { resume: ServiceId | null }>('unlock', { pin });
      ok = attempt.ok;
      if (ok) this.resume = attempt.resume;
      else this.setWait(attempt.waitMs);
      return attempt;
    } finally {
      // Still set after a success: the animation is what opens the shell.
      if (!ok) this.#unlocking = false;
    }
  }

  /** Saves the first PIN, which also unlocks. */
  async create(pin: string) {
    this.#unlocking = true;
    let ok = false;
    try {
      this.resume = await invoke<ServiceId | null>('set_pin', { pin });
      this.hasPin = true;
      ok = true;
    } finally {
      if (!ok) this.#unlocking = false;
    }
  }

  /** The success animation is over: the shell appears under the fading lock screen. */
  reveal() {
    this.#unlocking = false;
    this.first = false;
    this.#show('revealing');
  }

  /** The lock screen has gone. Service pages may be shown from here on. */
  open() {
    this.#show('open');
  }
}

export const lock = new Lock();

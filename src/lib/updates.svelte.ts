// Finding, showing and installing a new version. Rust does the work
// (updates.rs) and decides when the popup may open. The state lives here so it
// survives closing Settings and the popup.
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';

export type AvailableUpdate = {
  version: string;
  current: string;
  /** The release notes as written. Never render them as HTML: see releaseNotes.ts. */
  notes: string | null;
  date: string | null;
  sizeBytes: number | null;
};
type UpdateState = {
  auto: boolean;
  lastCheckedMs: number | null;
  available: AvailableUpdate | null;
  skipped: string | null;
  popupPending: boolean;
  popupOpen: boolean;
  installing: boolean;
};
export type UpdateProgress = { downloaded: number; total: number | null };
export type PopupChoice = 'later' | 'skip' | 'dismiss';

type Phase = 'idle' | 'checking' | 'current' | 'downloading' | 'installing' | 'error';

/** How long a finished download stays full before "Installing…" takes its place. */
const FULL = 200;

class Updates {
  phase = $state<Phase>('idle');
  progress = $state<UpdateProgress>({ downloaded: 0, total: null });
  error = $state('');
  /** Which step the error is about. */
  failed = $state<'check' | 'install'>('check');
  /** Set when the tray asked for the check, so About scrolls into view. */
  revealing = $state(false);
  busy = $derived(this.phase === 'checking' || this.phase === 'downloading' || this.phase === 'installing');
  /** An update can't be put off any more once its download has started. */
  underway = $derived(this.phase === 'downloading' || this.phase === 'installing');

  auto = $state(true);
  lastChecked = $state<number | null>(null);
  available = $state.raw<AvailableUpdate | null>(null);
  skipped = $state<string | null>(null);
  /** What the title bar offers: any update that isn't skipped. */
  offered = $derived(this.available && this.available.version !== this.skipped ? this.available : null);

  /** What the open popup shows. It stays the same even if a newer version is found meanwhile. */
  popup = $state.raw<AvailableUpdate | null>(null);

  #heard = 0;
  #opening = false;
  #joined = false;

  /** Follows Rust. `show` runs when it says that the popup may open. Returns a cleanup. */
  start(show: () => void) {
    let disposed = false;
    const cleanup: (() => void)[] = [];
    void (async () => {
      const shell = getCurrentWebview();
      for (const stop of [
        await shell.listen<UpdateState>('update-state', ({ payload }) => this.#follow(payload)),
        await shell.listen('update-popup', show),
        await shell.listen<UpdateProgress>('update-progress', ({ payload }) => this.#downloaded(payload)),
        await shell.listen('update-installing', () => this.#installing()),
      ]) {
        if (disposed) stop();
        else cleanup.push(stop);
      }
      const heard = this.#heard;
      const state = await invoke<UpdateState>('update_state');
      if (disposed) return;
      if (heard === this.#heard) this.#follow(state);
      // This shell was reloaded while the popup was open, and the page is still hidden for it.
      if (state.popupOpen) show();
    })().catch(() => console.error('Could not follow updates.'));
    return () => {
      disposed = true;
      cleanup.forEach((stop) => stop());
    };
  }

  #follow(state: UpdateState) {
    this.#heard += 1;
    this.auto = state.auto;
    this.lastChecked = state.lastCheckedMs;
    this.available = state.available;
    this.skipped = state.skipped;
    // A shell that was reloaded during an install joins it, and hears only this when it ends.
    if (state.installing && this.phase === 'idle') {
      this.#joined = true;
      this.phase = 'downloading';
    } else if (!state.installing && this.#joined) {
      this.#joined = false;
      this.phase = 'idle';
    }
  }

  async check({ reveal = false } = {}) {
    if (reveal) this.revealing = true;
    if (this.busy) return;
    this.phase = 'checking';
    try {
      const { available } = await invoke<{ available: boolean }>('check_for_update');
      this.#follow(await invoke<UpdateState>('update_state'));
      // Update now was pressed in the meantime.
      if (this.underway) return;
      this.phase = available ? 'idle' : 'current';
    } catch (cause) {
      if (!this.underway) this.#fail('check', cause);
    }
  }

  async install() {
    if (this.underway) return;
    this.progress = { downloaded: 0, total: null };
    this.phase = 'downloading';
    try {
      // On success this never answers: the installer closes the app.
      await invoke('install_update');
    } catch (cause) {
      this.#fail('install', cause);
    }
  }

  retry() {
    return this.failed === 'install' ? this.install() : this.check();
  }

  /** Asks Rust to hide the service page, then draws the popup where it was. */
  async show() {
    if (this.popup || this.#opening) return;
    this.#opening = true;
    const heard = this.#heard;
    try {
      await invoke('update_popup_shown');
      const state = await invoke<UpdateState>('update_state');
      this.#follow(state);
      if (this.phase === 'error' && this.failed === 'check') this.phase = 'idle';
      // oriole may have locked in the meantime, which closed it again.
      if (state.popupOpen) this.popup = state.available;
    } catch (cause) {
      if (heard === this.#heard) console.error('Could not show the update:', cause);
    } finally {
      this.#opening = false;
    }
  }

  /** The popup starts to leave. `finish` is for when it has gone. */
  hide(choice: PopupChoice) {
    if (!this.popup) return;
    // The title bar's button leaves together with it.
    if (choice === 'skip') this.skipped = this.popup.version;
    this.popup = null;
    if (this.phase === 'error') this.phase = 'idle';
  }

  /** The popup has gone: Rust remembers the choice and shows the page again. */
  finish(choice: PopupChoice) {
    return invoke('update_popup_closed', { choice });
  }

  /** oriole locked, which closed the popup without a choice. */
  reset() {
    this.popup = null;
  }

  #downloaded(progress: UpdateProgress) {
    if (this.phase === 'downloading') this.progress = progress;
  }

  #installing() {
    if (this.phase !== 'downloading') return;
    const { total } = this.progress;
    if (total) this.progress = { downloaded: total, total };
    setTimeout(() => {
      if (this.phase === 'downloading') this.phase = 'installing';
    }, FULL);
  }

  #fail(step: 'check' | 'install', cause: unknown) {
    this.failed = step;
    this.error = cause instanceof Error ? cause.message : String(cause);
    this.phase = 'error';
  }
}

export const updates = new Updates();

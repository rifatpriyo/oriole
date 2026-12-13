// The notification history as the shell sees it. Rust keeps the list, in
// memory only (history.rs), and sends it on every change while unlocked.
// Nothing here may store or log what an entry says.
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { dnd } from './dnd.svelte';
import type { HistoryEntry } from './history';

type Snapshot = { entries: HistoryEntry[]; unseen: number };

class History {
  /** Newest first. */
  entries = $state.raw<HistoryEntry[]>([]);
  unseen = $state(0);
  open = $state(false);
  error = $state('');
  /** The last thing the button's icon reacted to. The count tells two of the same apart. */
  moved = $state<{ count: number; how: 'swing' | 'turn' }>({ count: 0, how: 'turn' });
  /** The button should take the keyboard. It clears this itself. */
  wantsButton = $state(false);
  /** Whether the list last grew or shrank, which decides when the gap closes. */
  change: 'grew' | 'shrank' = 'grew';

  /** Counts what Rust has sent, so an older answer can be told apart. */
  #heard = 0;

  /** Follows Rust. Returns a cleanup. */
  start() {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void getCurrentWebview()
      .listen<Snapshot>('history-changed', ({ payload }) => {
        this.#heard += 1;
        this.#apply(payload, true);
      })
      .then((stop) => {
        if (disposed) stop();
        else unlisten = stop;
      })
      .catch(() => console.error('Could not follow the notification history.'));
    return () => {
      disposed = true;
      unlisten?.();
    };
  }

  /** oriole unlocked. Rust sent nothing while it was locked, so ask for the list. */
  load() {
    const heard = this.#heard;
    void invoke<Snapshot>('notification_history')
      .then((snapshot) => {
        if (heard === this.#heard) this.#apply(snapshot, false);
      })
      .catch(() => console.error('Could not load the notification history.'));
  }

  #apply(next: Snapshot, live: boolean) {
    // Do not disturb keeps the icon still too.
    if (live && !this.open && this.unseen > 0 && next.unseen > this.unseen && !dnd.current.on) this.#move('swing');
    // Marking entries seen sends the same list again. Keeping the one that is
    // drawn lets its rows finish moving.
    const same = next.entries.length === this.entries.length
      && next.entries.every(({ id, read }, index) => id === this.entries[index].id && read === this.entries[index].read);
    if (!same) {
      this.change = (next.entries[0]?.id ?? 0) > (this.entries[0]?.id ?? 0) ? 'grew' : 'shrank';
      this.entries = next.entries;
    }
    this.unseen = next.unseen;
    if (this.open && next.unseen > 0) this.#see();
  }

  #move(how: 'swing' | 'turn') {
    this.moved = { count: this.moved.count + 1, how };
  }

  #see() {
    void invoke('mark_history_seen').catch(() => {});
  }

  show() {
    if (this.open) return;
    this.open = true;
    this.error = '';
    this.#move('turn');
    if (this.unseen > 0) this.#see();
  }

  /** Closes the panel. `toButton` sends the keyboard back to the button that opened it. */
  close(toButton = false) {
    if (!this.open) return;
    this.open = false;
    if (toButton) this.wantsButton = true;
  }

  /** oriole locked. */
  reset() {
    this.open = false;
    this.entries = [];
    this.unseen = 0;
    this.error = '';
    this.wantsButton = false;
    // An answer still on its way is from before.
    this.#heard += 1;
  }

  async dismiss(id: number) {
    this.error = '';
    try {
      await invoke('dismiss_history_entry', { id });
    } catch {
      this.error = 'Could not dismiss the notification. Try again.';
    }
  }

  async clear() {
    this.error = '';
    try {
      await invoke('clear_notification_history');
    } catch {
      this.error = 'Could not clear the notifications. Try again.';
    }
  }
}

export const history = new History();

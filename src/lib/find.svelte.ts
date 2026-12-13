// Find in page as the shell sees it. Rust searches the open service with
// WebView2's own find (find.rs). This file keeps the bar's state, paces the
// searches and drops answers that arrive too late.
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import type { FindResult } from './find';
import type { ServiceId } from './shell';

/** How long typing must pause before a search. */
const TYPING = 150;
/** The engine can report nothing just before it reports the matches, so nothing has to last this long. */
const SETTLE = 200;

class Find {
  open = $state(false);
  /** Kept when the bar closes, and offered again the next time. Locking forgets it. */
  term = $state('');
  matchCase = $state(false);
  wholeWord = $state(false);
  /** Null until a search has been answered. */
  matches = $state<number | null>(null);
  active = $state<number | null>(null);
  busy = $state(false);
  /** The page is still loading. Rust searches once it has. */
  waiting = $state(false);
  error = $state('');
  /** Counts the times a search stopped finding anything, for the field's nudge. */
  misses = $state(0);
  /** The last step through the matches, for the small movement that answers it. */
  step = $state({ count: 0, forward: true });
  /** The field should take the keyboard. The bar clears it. */
  wantsFocus = $state(false);

  /** The service on screen, or null while a pane or the start screen is. */
  #service = $state<ServiceId | null>(null);
  #typing: ReturnType<typeof setTimeout> | undefined;
  #settling: ReturnType<typeof setTimeout> | undefined;
  /** Counts this shell's searches. Only the latest one's answer is used. */
  #asked = 0;
  #asking = false;
  /** The newest search Rust has told us about, and the newest it has answered. */
  #request = 0;
  #answered = 0;

  /** Follows Rust. Returns a cleanup. */
  start() {
    let disposed = false;
    const cleanup: (() => void)[] = [];
    void (async () => {
      const shell = getCurrentWebview();
      const listeners = await Promise.all([
        shell.listen<FindResult>('find-result', ({ payload }) => this.#answer(payload)),
        shell.listen<{ serviceId: ServiceId }>('find-open', ({ payload }) => {
          if (payload.serviceId === this.#service) this.show();
        }),
        shell.listen('find-close', () => this.close()),
      ]);
      if (disposed) listeners.forEach((unlisten) => unlisten());
      else cleanup.push(...listeners);
    })().catch((cause) => console.error('Could not listen for find results:', cause));
    return () => {
      disposed = true;
      cleanup.forEach((unlisten) => unlisten());
    };
  }

  /** The service on screen changed. An open bar searches the new one for the same term. */
  follow(service: ServiceId | null) {
    if (service === this.#service) return;
    this.#service = service;
    this.#clear();
    if (service && this.open) void this.#search();
  }

  /** Opens the bar, or goes back to its field. */
  show() {
    if (!this.#service) return;
    this.wantsFocus = true;
    if (this.open) return;
    this.open = true;
    void this.#search();
  }

  /** Closes the bar, clears the highlights and gives the page the keyboard. */
  close() {
    if (!this.open) return;
    const service = this.#service;
    this.open = false;
    this.#clear();
    if (!service) return;
    void invoke('find_stop', { serviceId: service })
      .then(() => invoke('focus_service', { serviceId: service }))
      .catch((cause) => console.error('Could not close the find bar:', cause));
  }

  /** oriole locked. Rust has already ended the search. */
  reset() {
    this.open = false;
    this.term = '';
    this.matchCase = false;
    this.wholeWord = false;
    this.#clear();
  }

  type(term: string) {
    this.term = term;
    clearTimeout(this.#typing);
    if (term) {
      this.#typing = setTimeout(() => void this.#search(), TYPING);
    } else {
      this.#clear();
      void this.#search();
    }
  }

  toggle(option: 'matchCase' | 'wholeWord') {
    this[option] = !this[option];
    if (this.term) void this.#search();
  }

  /** Goes to the next or the previous match. Rust wraps around at the ends. */
  go(forward: boolean) {
    if (!this.term || !this.#service) return;
    // Typed just now, or nothing found the last time: look again instead.
    if (this.#typing !== undefined || !this.matches) {
      if (!this.busy || this.#typing !== undefined) void this.#search();
      return;
    }
    this.step = { count: this.step.count + 1, forward };
    void invoke(forward ? 'find_next' : 'find_previous', { serviceId: this.#service })
      .catch((cause) => (this.error = String(cause)));
  }

  async #search() {
    this.#cancelTyping();
    clearTimeout(this.#settling);
    const service = this.#service;
    if (!service || !this.open) return;
    const ask = ++this.#asked;
    this.#asking = true;
    this.busy = this.term !== '';
    this.error = '';
    try {
      const { requestId, waiting } = await invoke<{ requestId: number; waiting: boolean }>('find_start', {
        serviceId: service,
        term: this.term,
        matchCase: this.matchCase,
        wholeWord: this.wholeWord,
      });
      this.#request = Math.max(this.#request, requestId);
      if (ask !== this.#asked) return;
      // The answer can arrive before this does.
      this.waiting = waiting && this.#answered < requestId;
    } catch (cause) {
      if (ask !== this.#asked) return;
      this.#forget();
      this.error = String(cause);
    } finally {
      if (ask === this.#asked) this.#asking = false;
    }
  }

  #answer(result: FindResult) {
    // While a search is on its way to Rust, what is known so far is about the last one.
    if (result.requestId < this.#request || (this.#asking && result.requestId === this.#request)) return;
    this.#request = result.requestId;
    this.#answered = result.requestId;
    if (result.serviceId !== this.#service || !this.open) return;
    clearTimeout(this.#settling);
    if (!result.searching) {
      // Rust also ends a search when its page is leaving, with a new one already on its way.
      if (!this.#asking) this.#forget();
      return;
    }
    this.waiting = false;
    if (result.matches === 0 && this.matches !== 0) {
      this.#settling = setTimeout(() => {
        this.matches = 0;
        this.active = null;
        this.busy = false;
        this.misses += 1;
      }, SETTLE);
      return;
    }
    this.matches = result.matches;
    this.active = result.active;
    this.busy = false;
  }

  #cancelTyping() {
    clearTimeout(this.#typing);
    this.#typing = undefined;
  }

  /** Forgets the numbers of the last search. */
  #forget() {
    clearTimeout(this.#settling);
    this.matches = null;
    this.active = null;
    this.busy = false;
    this.waiting = false;
  }

  /** The same, and an answer still on its way no longer counts. */
  #clear() {
    this.#cancelTyping();
    this.#asked += 1;
    this.#asking = false;
    this.error = '';
    this.#forget();
  }
}

export const find = new Find();
